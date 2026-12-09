#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, Env,
};

const ADMIN: soroban_sdk::Symbol = symbol_short!("ADMIN");
const ESCROW_TTL_THRESHOLD: u32 = 200_000;
const ESCROW_TTL_EXTEND_TO: u32 = 500_000;
const MAX_ESCROW_DURATION_LEDGERS: u32 = 518_400;
const ESCROW_TTL_GRACE_LEDGERS: u32 = 120_960;

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Escrow(u64),
    SupportedToken(Address),

}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum EscrowStatus {
    Created,
    Funded,
    Released,
    Refunded,
    Cancelled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Escrow {
    pub id: u64,
    pub buyer: Address,
    pub seller: Address,
    pub token: Address,
    pub amount: i128,
    pub expires_at: u32,
    pub status: EscrowStatus,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum EscrowError {
    AlreadyExists = 1,
    NotFound = 2,
    InvalidTerms = 3,
    UnauthorizedState = 4,
    ExpiryNotReached = 5,
    EscrowExpired = 6,
    UnsupportedToken = 7,
}

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    pub fn __constructor(env: &Env, admin: Address) {
        env.storage().instance().set(&ADMIN, &admin);
    }

    pub fn admin(env: &Env) -> Address {
        Self::bump_instance_ttl(env);
        env.storage().instance().get(&ADMIN).expect("contract administrator not initialized")
    }

    pub fn version(env: &Env) -> u32 {
        Self::bump_instance_ttl(env);
        3
    }

    /// Enable or disable an asset. Only the configured contract administrator may change policy.
    pub fn set_supported_token(
        env: &Env,
        token_address: Address,
        enabled: bool,
    ) {
        Self::bump_instance_ttl(env);
        let admin: Address = env.storage().instance().get(&ADMIN).expect("admin not initialized");
        admin.require_auth();
        env.storage().instance().set(&DataKey::SupportedToken(token_address), &enabled);
    }

    pub fn is_supported_token(env: &Env, token_address: Address) -> bool {
        Self::bump_instance_ttl(env);
        env.storage().instance().get(&DataKey::SupportedToken(token_address)).unwrap_or(false)
    }

    /// Create immutable terms. Funds move only when the buyer calls fund.
    pub fn create(
        env: &Env,
        id: u64,
        buyer: Address,
        seller: Address,
        token_address: Address,
        amount: i128,
        expires_at: u32,
    ) -> Result<(), EscrowError> {
        Self::bump_instance_ttl(env);
        buyer.require_auth();

        if !Self::is_supported_token(env, token_address.clone()) {
            return Err(EscrowError::UnsupportedToken);
        }

        let current_ledger = env.ledger().sequence();
        if amount <= 0
            || buyer == seller
            || expires_at <= current_ledger
            || expires_at - current_ledger > MAX_ESCROW_DURATION_LEDGERS
        {
            return Err(EscrowError::InvalidTerms);
        }

        let key = DataKey::Escrow(id);
        if env.storage().persistent().has(&key) {
            return Err(EscrowError::AlreadyExists);
        }

        let escrow = Escrow {
            id,
            buyer,
            seller,
            token: token_address,
            amount,
            expires_at,
            status: EscrowStatus::Created,
        };
        if Self::required_ttl(env, &escrow) > env.storage().max_ttl() {
            return Err(EscrowError::InvalidTerms);
        }
        env.storage().persistent().set(&key, &escrow);
        Self::extend_escrow_ttl(env, &key, &escrow);
        env.events().publish((symbol_short!("escrow"), symbol_short!("created")), id);
        Ok(())
    }

    /// Transfer the exact agreed amount from buyer into this contract.
    pub fn fund(env: &Env, id: u64) -> Result<(), EscrowError> {
        Self::bump_instance_ttl(env);
        let mut escrow = Self::load(env, id)?;
        if escrow.status != EscrowStatus::Created {
            return Err(EscrowError::UnauthorizedState);
        }
        if !Self::is_supported_token(env, escrow.token.clone()) {
            return Err(EscrowError::UnsupportedToken);
        }
        if env.ledger().sequence() >= escrow.expires_at {
            return Err(EscrowError::EscrowExpired);
        }

        escrow.buyer.require_auth();
        let client = token::Client::new(env, &escrow.token);
        client.transfer(&escrow.buyer, &env.current_contract_address(), &escrow.amount);

        escrow.status = EscrowStatus::Funded;
        Self::save(env, &escrow);
        env.events().publish((symbol_short!("escrow"), symbol_short!("funded")), id);
        Ok(())
    }

    /// Buyer authorizes release to the seller fixed in the original terms.
    pub fn release(env: &Env, id: u64) -> Result<(), EscrowError> {
        Self::bump_instance_ttl(env);
        let mut escrow = Self::load(env, id)?;
        if escrow.status != EscrowStatus::Funded {
            return Err(EscrowError::UnauthorizedState);
        }

        escrow.buyer.require_auth();
        let client = token::Client::new(env, &escrow.token);
        client.transfer(&env.current_contract_address(), &escrow.seller, &escrow.amount);

        escrow.status = EscrowStatus::Released;
        Self::save(env, &escrow);
        env.events().publish((symbol_short!("escrow"), symbol_short!("released")), id);
        Ok(())
    }

    /// Anyone may trigger the refund after expiry; funds always return to the fixed buyer.
    /// This avoids permanently locking funds if the buyer becomes inactive.
    pub fn refund(env: &Env, id: u64) -> Result<(), EscrowError> {
        Self::bump_instance_ttl(env);
        let mut escrow = Self::load(env, id)?;
        if escrow.status != EscrowStatus::Funded {
            return Err(EscrowError::UnauthorizedState);
        }
        if env.ledger().sequence() < escrow.expires_at {
            return Err(EscrowError::ExpiryNotReached);
        }

        // Permissionless trigger: the beneficiary is immutable and cannot be redirected.
        let client = token::Client::new(env, &escrow.token);
        client.transfer(&env.current_contract_address(), &escrow.buyer, &escrow.amount);

        escrow.status = EscrowStatus::Refunded;
        Self::save(env, &escrow);
        env.events().publish((symbol_short!("escrow"), symbol_short!("refunded")), id);
        Ok(())
    }

    /// An agreement can be cancelled only before it is funded.
    pub fn cancel(env: &Env, id: u64) -> Result<(), EscrowError> {
        Self::bump_instance_ttl(env);
        let mut escrow = Self::load(env, id)?;
        if escrow.status != EscrowStatus::Created {
            return Err(EscrowError::UnauthorizedState);
        }

        escrow.buyer.require_auth();
        escrow.status = EscrowStatus::Cancelled;
        Self::save(env, &escrow);
        env.events().publish((symbol_short!("escrow"), symbol_short!("cancelled")), id);
        Ok(())
    }

    pub fn get_escrow(env: &Env, id: u64) -> Result<Escrow, EscrowError> {
        Self::bump_instance_ttl(env);
        Self::load(env, id)
    }

    fn bump_instance_ttl(env: &Env) {
        env.storage().instance().extend_ttl(ESCROW_TTL_THRESHOLD, ESCROW_TTL_EXTEND_TO);
    }

    fn required_ttl(env: &Env, escrow: &Escrow) -> u32 {
        let remaining = match escrow.status {
            EscrowStatus::Created | EscrowStatus::Funded => {
                escrow.expires_at.saturating_sub(env.ledger().sequence())
                    .saturating_add(ESCROW_TTL_GRACE_LEDGERS)
            }
            _ => 0,
        };
        ESCROW_TTL_EXTEND_TO.max(remaining)
    }

    fn extend_escrow_ttl(env: &Env, key: &DataKey, escrow: &Escrow) {
        let ttl = Self::required_ttl(env, escrow);
        env.storage().instance().extend_ttl(ttl, ttl);
        env.storage().persistent().extend_ttl(key, ttl, ttl);
    }

    fn load(env: &Env, id: u64) -> Result<Escrow, EscrowError> {
        let key = DataKey::Escrow(id);
        let escrow = env.storage().persistent().get(&key).ok_or(EscrowError::NotFound)?;
        Self::extend_escrow_ttl(env, &key, &escrow);
        Ok(escrow)
    }

    fn save(env: &Env, escrow: &Escrow) {
        let key = DataKey::Escrow(escrow.id);
        env.storage().persistent().set(&key, escrow);
        Self::extend_escrow_ttl(env, &key, escrow);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::{storage::{Instance as _, Persistent as _}, Address as _, Ledger}, token::StellarAssetClient};

    #[test]
    fn buyer_funds_and_releases_exact_amount_to_seller() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);
        StellarAssetClient::new(&env, &token_address).mint(&buyer, &1_000);

        let expiry = env.ledger().sequence() + 100;
        client.create(&1, &buyer, &seller, &token_address, &250, &expiry);
        client.fund(&1);

        let token = token::Client::new(&env, &token_address);
        assert_eq!(token.balance(&contract_id), 250);
        client.release(&1);
        assert_eq!(token.balance(&seller), 250);
        assert_eq!(token.balance(&contract_id), 0);
        assert_eq!(client.get_escrow(&1).status, EscrowStatus::Released);
    }

    #[test]
    fn refund_is_blocked_until_expiry_then_returns_funds() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);
        StellarAssetClient::new(&env, &token_address).mint(&buyer, &1_000);

        let expiry = env.ledger().sequence() + 10;
        client.create(&2, &buyer, &seller, &token_address, &250, &expiry);
        client.fund(&2);
        assert_eq!(client.try_refund(&2), Err(Ok(EscrowError::ExpiryNotReached)));

        env.ledger().with_mut(|ledger| ledger.sequence_number = expiry);
        // Disable mocked account authorization: expiry refund must be permissionless.
        env.set_auths(&[]);
        client.refund(&2);
        let token = token::Client::new(&env, &token_address);
        assert_eq!(token.balance(&buyer), 1_000);
        assert_eq!(token.balance(&contract_id), 0);
        assert_eq!(client.get_escrow(&2).status, EscrowStatus::Refunded);
    }

    #[test]
    fn duplicate_creation_and_second_release_are_rejected() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);
        StellarAssetClient::new(&env, &token_address).mint(&buyer, &1_000);

        let expiry = env.ledger().sequence() + 100;
        client.create(&3, &buyer, &seller, &token_address, &250, &expiry);
        client.fund(&3);
        assert_eq!(
            client.try_create(&3, &buyer, &seller, &token_address, &250, &expiry),
            Err(Ok(EscrowError::AlreadyExists))
        );
        client.release(&3);
        assert_eq!(client.try_release(&3), Err(Ok(EscrowError::UnauthorizedState)));
    }

    #[test]
    fn unfunded_agreement_can_be_cancelled_and_not_funded_afterward() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);

        let expiry = env.ledger().sequence() + 100;
        client.create(&4, &buyer, &seller, &token_address, &100, &expiry);
        client.cancel(&4);
        assert_eq!(client.get_escrow(&4).status, EscrowStatus::Cancelled);
        assert_eq!(client.try_fund(&4), Err(Ok(EscrowError::UnauthorizedState)));
    }

    #[test]
    fn rejects_invalid_terms_and_funding_at_expiry() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);

        let expiry = env.ledger().sequence() + 10;
        assert_eq!(
            client.try_create(&10, &buyer, &seller, &token_address, &0, &expiry),
            Err(Ok(EscrowError::InvalidTerms))
        );
        assert_eq!(
            client.try_create(
                &13,
                &buyer,
                &seller,
                &token_address,
                &100,
                &(env.ledger().sequence() + MAX_ESCROW_DURATION_LEDGERS + 1),
            ),
            Err(Ok(EscrowError::InvalidTerms))
        );

        client.create(&11, &buyer, &seller, &token_address, &100, &expiry);
        env.ledger().with_mut(|ledger| ledger.sequence_number = expiry);
        assert_eq!(
            client.try_fund(&11),
            Err(Ok(EscrowError::EscrowExpired))
        );
        assert_eq!(client.get_escrow(&11).status, EscrowStatus::Created);
    }

    #[test]
    fn insufficient_balance_does_not_advance_escrow_state() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);

        let expiry = env.ledger().sequence() + 100;
        client.create(&12, &buyer, &seller, &token_address, &100, &expiry);
        assert!(client.try_fund(&12).is_err());
        assert_eq!(client.get_escrow(&12).status, EscrowStatus::Created);
        assert_eq!(token::Client::new(&env, &token_address).balance(&contract_id), 0);
    }


    #[test]
    fn unsupported_assets_are_rejected_until_admin_enables_them() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        let expiry = env.ledger().sequence() + 100;

        // Only the configured administrator may change the supported-asset list.
        assert!(client.try_set_supported_token(&token_address, &true).is_err());
        env.mock_all_auths();
        assert_eq!(
            client.try_create(&20, &buyer, &seller, &token_address, &100, &expiry),
            Err(Ok(EscrowError::UnsupportedToken))
        );
        client.set_supported_token(&token_address, &true);
        assert!(client.is_supported_token(&token_address));
        StellarAssetClient::new(&env, &token_address).mint(&buyer, &100);
        client.create(&20, &buyer, &seller, &token_address, &100, &expiry);

        // Disabling an asset blocks new funding, but does not trap already-funded escrow.
        client.set_supported_token(&token_address, &false);
        assert_eq!(
            client.try_fund(&20),
            Err(Ok(EscrowError::UnsupportedToken))
        );
        client.set_supported_token(&token_address, &true);
        client.fund(&20);
        client.set_supported_token(&token_address, &false);
        env.ledger().with_mut(|ledger| ledger.sequence_number = expiry);
        env.set_auths(&[]);
        client.refund(&20);
        assert_eq!(client.get_escrow(&20).status, EscrowStatus::Refunded);
        assert_eq!(token::Client::new(&env, &token_address).balance(&buyer), 100);
    }

    #[test]
    fn escrow_reads_refresh_persistent_storage_ttl() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);
        let expiry = env.ledger().sequence() + 100;
        client.create(&21, &buyer, &seller, &token_address, &100, &expiry);

        env.ledger().with_mut(|ledger| ledger.sequence_number += 450_000);
        let _ = client.get_escrow(&21);
        let (ttl, instance_ttl) = env.as_contract(&contract_id, || {
            (
                env.storage().persistent().get_ttl(&DataKey::Escrow(21)),
                env.storage().instance().get_ttl(),
            )
        });
        assert!(ttl > ESCROW_TTL_THRESHOLD);
        assert!(instance_ttl > ESCROW_TTL_THRESHOLD);
    }


    #[test]
    fn buyer_authorization_is_required_for_create_fund_release_and_cancel() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let token_address = env.register_stellar_asset_contract(admin.clone());
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);
        client.set_supported_token(&token_address, &true);
        StellarAssetClient::new(&env, &token_address).mint(&buyer, &200);
        let expiry = env.ledger().sequence() + 100;
        client.create(&30, &buyer, &seller, &token_address, &100, &expiry);
        client.create(&31, &buyer, &seller, &token_address, &100, &expiry);

        // No account signatures are available for buyer-controlled transitions.
        env.set_auths(&[]);
        assert!(client.try_fund(&30).is_err());
        assert!(client.try_cancel(&31).is_err());
        assert!(client.try_create(&32, &buyer, &seller, &token_address, &100, &expiry).is_err());

        env.mock_all_auths();
        client.fund(&30);
        env.set_auths(&[]);
        assert!(client.try_release(&30).is_err());
    }
}
