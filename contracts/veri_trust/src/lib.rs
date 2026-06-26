#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Warranty(Symbol), // Maps a Product ID string to its Warranty details
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WarrantyInfo {
    pub manufacturer: Address,
    pub owner: Address,
    pub expires_at: u64,
    pub is_active: bool,
}

#[contract]
pub struct VeriTrustContract;

#[contractimpl]
impl VeriTrustContract {
    /// Registers a new product warranty on-chain. Only executable by the manufacturer.
    pub fn register_warranty(
        env: Env,
        manufacturer: Address,
        product_id: Symbol,
        owner: Address,
        duration_seconds: u64,
    ) {
        manufacturer.require_auth();

        let key = DataKey::Warranty(product_id.clone());
        if env.storage().persistent().has(&key) {
            panic!("Warranty already registered for this product ID");
        }

        let current_time = env.ledger().timestamp();
        let expires_at = current_time + duration_seconds;

        let warranty = WarrantyInfo {
            manufacturer,
            owner,
            expires_at,
            is_active: true,
        };

        env.storage().persistent().set(&key, &warranty);
    }

    /// Verifies if a product warranty is valid and active.
    pub fn verify_warranty(env: Env, product_id: Symbol) -> bool {
        let key = DataKey::Warranty(product_id);
        if !env.storage().persistent().has(&key) {
            return false;
        }

        let warranty: WarrantyInfo = env.storage().persistent().get(&key).unwrap();
        let current_time = env.ledger().timestamp();

        warranty.is_active && current_time < warranty.expires_at
    }

    /// Revokes or voids a warranty (e.g., if a return or refund occurs).
    pub fn void_warranty(env: Env, manufacturer: Address, product_id: Symbol) {
        manufacturer.require_auth();

        let key = DataKey::Warranty(product_id);
        if !env.storage().persistent().has(&key) {
            panic!("Warranty record not found");
        }

        let mut warranty: WarrantyInfo = env.storage().persistent().get(&key).unwrap();
        if warranty.manufacturer != manufacturer {
            panic!("Unauthorized: Caller is not the issuing manufacturer");
        }

        warranty.is_active = false;
        env.storage().persistent().set(&key, &warranty);
    }
}