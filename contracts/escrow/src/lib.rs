#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env};

const ADMIN: soroban_sdk::Symbol = symbol_short!("ADMIN");

/// Initial escrow contract shell.
///
/// Escrow lifecycle and token custody methods are intentionally not exposed
/// until their authorization, expiry and asset-handling rules are specified
/// and covered by tests.
#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    /// Set the initial administrator once, at contract construction.
    pub fn __constructor(env: &Env, admin: Address) {
        env.storage().instance().set(&ADMIN, &admin);
    }

    /// Return the configured administrator.
    pub fn admin(env: &Env) -> Address {
        env.storage()
            .instance()
            .get(&ADMIN)
            .expect("contract administrator not initialized")
    }

    /// Return the contract interface version.
    pub fn version(_env: &Env) -> u32 {
        1
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn constructor_sets_admin_and_exposes_version() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let contract_id = env.register(EscrowContract, (&admin,));
        let client = EscrowContractClient::new(&env, &contract_id);

        assert_eq!(client.admin(), admin);
        assert_eq!(client.version(), 1);
    }
}
