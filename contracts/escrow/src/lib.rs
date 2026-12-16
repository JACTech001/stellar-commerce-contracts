#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, Env,
};

const BUYER: soroban_sdk::Symbol = symbol_short!("BUYER");
const SELLER: soroban_sdk::Symbol = symbol_short!("SELLER");
const TOKEN: soroban_sdk::Symbol = symbol_short!("TOKEN");
const AMOUNT: soroban_sdk::Symbol = symbol_short!("AMOUNT");
const EXPIRY: soroban_sdk::Symbol = symbol_short!("EXPIRY");
const STATUS: soroban_sdk::Symbol = symbol_short!("STATUS");

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EscrowStatus {
    Created,
    Funded,
    Released,
    Refunded,
}

/// A single-agreement escrow. Deploy one instance for each agreement.
#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    /// Configure immutable agreement terms. Expiry is a Unix ledger timestamp.
    pub fn __constructor(
        env: &Env,
        buyer: Address,
        seller: Address,
        token_address: Address,
        amount: i128,
        expiry: u64,
    ) {
        if buyer == seller || amount <= 0 || expiry <= env.ledger().timestamp() {
            panic!("invalid escrow terms");
        }

        env.storage().instance().set(&BUYER, &buyer);
        env.storage().instance().set(&SELLER, &seller);
        env.storage().instance().set(&TOKEN, &token_address);
        env.storage().instance().set(&AMOUNT, &amount);
        env.storage().instance().set(&EXPIRY, &expiry);
        env.storage()
            .instance()
            .set(&STATUS, &EscrowStatus::Created);
    }

    /// Deposit the exact agreed amount. Only the buyer may fund the escrow.
    pub fn fund(env: &Env) {
        Self::require_status(env, EscrowStatus::Created);
        let buyer: Address = Self::get(env, &BUYER);
        buyer.require_auth();

        let token_address: Address = Self::get(env, &TOKEN);
        let amount: i128 = Self::get(env, &AMOUNT);
        let contract_address = env.current_contract_address();
        token::Client::new(env, &token_address).transfer(&buyer, &contract_address, &amount);

        env.storage()
            .instance()
            .set(&STATUS, &EscrowStatus::Funded);
    }

    /// Release the escrowed amount to the agreed seller with buyer approval.
    pub fn release(env: &Env) {
        Self::require_status(env, EscrowStatus::Funded);
        let buyer: Address = Self::get(env, &BUYER);
        buyer.require_auth();

        let seller: Address = Self::get(env, &SELLER);
        let token_address: Address = Self::get(env, &TOKEN);
        let amount: i128 = Self::get(env, &AMOUNT);
        token::Client::new(env, &token_address).transfer(
            &env.current_contract_address(),
            &seller,
            &amount,
        );

        env.storage()
            .instance()
            .set(&STATUS, &EscrowStatus::Released);
    }

    /// Return funds to the buyer after the agreed expiry timestamp.
    pub fn refund(env: &Env) {
        Self::require_status(env, EscrowStatus::Funded);
        let expiry: u64 = Self::get(env, &EXPIRY);
        if env.ledger().timestamp() < expiry {
            panic!("escrow has not expired");
        }

        let buyer: Address = Self::get(env, &BUYER);
        buyer.require_auth();
        let token_address: Address = Self::get(env, &TOKEN);
        let amount: i128 = Self::get(env, &AMOUNT);
        token::Client::new(env, &token_address).transfer(
            &env.current_contract_address(),
            &buyer,
            &amount,
        );

        env.storage()
            .instance()
            .set(&STATUS, &EscrowStatus::Refunded);
    }

    pub fn status(env: &Env) -> EscrowStatus {
        Self::get(env, &STATUS)
    }

    pub fn buyer(env: &Env) -> Address {
        Self::get(env, &BUYER)
    }

    pub fn seller(env: &Env) -> Address {
        Self::get(env, &SELLER)
    }

    pub fn token(env: &Env) -> Address {
        Self::get(env, &TOKEN)
    }

    pub fn amount(env: &Env) -> i128 {
        Self::get(env, &AMOUNT)
    }

    pub fn expiry(env: &Env) -> u64 {
        Self::get(env, &EXPIRY)
    }

    fn require_status(env: &Env, expected: EscrowStatus) {
        let actual: EscrowStatus = Self::get(env, &STATUS);
        if actual != expected {
            panic!("invalid escrow state");
        }
    }

    fn get<T: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &soroban_sdk::Symbol) -> T {
        env.storage()
            .instance()
            .get(key)
            .expect("escrow storage not initialized")
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Ledger},
        token::{StellarAssetClient, TokenClient},
    };

    fn setup() -> (
        Env,
        EscrowContractClient<'static>,
        Address,
        Address,
        Address,
        Address,
    ) {
        let env = Env::default();
        env.mock_all_auths();
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let issuer = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(issuer.clone()).address();
        let amount: i128 = 500;
        let expiry: u64 = 100;
        let contract_id = env.register(
            EscrowContract,
            (&buyer, &seller, &token_id, &amount, &expiry),
        );
        let client = EscrowContractClient::new(&env, &contract_id);
        StellarAssetClient::new(&env, &token_id).mint(&buyer, &1_000);
        (env, client, buyer, seller, token_id, contract_id)
    }

    #[test]
    fn constructor_persists_immutable_terms() {
        let (_env, client, buyer, seller, token_id, _contract_id) = setup();
        assert_eq!(client.buyer(), buyer);
        assert_eq!(client.seller(), seller);
        assert_eq!(client.token(), token_id);
        assert_eq!(client.amount(), 500);
        assert_eq!(client.expiry(), 100);
        assert_eq!(client.status(), EscrowStatus::Created);
    }

    #[test]
    fn buyer_can_fund_and_release_exact_amount() {
        let (env, client, buyer, seller, token_id, contract_id) = setup();
        let token = TokenClient::new(&env, &token_id);

        client.fund();
        assert_eq!(token.balance(&buyer), 500);
        assert_eq!(token.balance(&contract_id), 500);
        assert_eq!(client.status(), EscrowStatus::Funded);

        client.release();
        assert_eq!(token.balance(&contract_id), 0);
        assert_eq!(token.balance(&seller), 500);
        assert_eq!(client.status(), EscrowStatus::Released);
    }

    #[test]
    fn buyer_can_reclaim_funds_after_expiry() {
        let (env, client, buyer, _seller, token_id, contract_id) = setup();
        let token = TokenClient::new(&env, &token_id);
        client.fund();

        env.ledger().with_mut(|ledger| ledger.timestamp = 100);
        client.refund();

        assert_eq!(token.balance(&contract_id), 0);
        assert_eq!(token.balance(&buyer), 1_000);
        assert_eq!(client.status(), EscrowStatus::Refunded);
    }

    #[test]
    #[should_panic(expected = "escrow has not expired")]
    fn refund_is_rejected_before_expiry() {
        let (_env, client, _buyer, _seller, _token_id, _contract_id) = setup();
        client.fund();
        client.refund();
    }

    #[test]
    #[should_panic(expected = "invalid escrow state")]
    fn cannot_fund_twice() {
        let (_env, client, _buyer, _seller, _token_id, _contract_id) = setup();
        client.fund();
        client.fund();
    }

    #[test]
    #[should_panic(expected = "invalid escrow state")]
    fn cannot_release_twice() {
        let (_env, client, _buyer, _seller, _token_id, _contract_id) = setup();
        client.fund();
        client.release();
        client.release();
    }
}
