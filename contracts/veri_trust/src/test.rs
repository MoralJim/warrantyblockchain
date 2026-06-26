#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Ledger, Address, Env, Symbol};

#[test]
fn test_register_and_verify_happy_path() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, VeriTrustContract);
    let client = VeriTrustContractClient::new(&env, &contract_id);

    let manufacturer = Address::generate(&env);
    let customer = Address::generate(&env);
    let product_id = symbol_short!("PROD123");
    let duration = 31536000; // 1 year

    client.register_warranty(&manufacturer, &product_id, &customer, &duration);

    let is_valid = client.verify_warranty(&product_id);
    assert!(is_valid);
}

#[test]
#[should_panic(expected = "Warranty already registered for this product ID")]
fn test_duplicate_registration_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, VeriTrustContract);
    let client = VeriTrustContractClient::new(&env, &contract_id);

    let manufacturer = Address::generate(&env);
    let customer = Address::generate(&env);
    let product_id = symbol_short!("DUP456");

    client.register_warranty(&manufacturer, &product_id, &customer, &3600);
    client.register_warranty(&manufacturer, &product_id, &customer, &3600);
}

#[test]
fn test_state_verification() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, VeriTrustContract);
    let client = VeriTrustContractClient::new(&env, &contract_id);

    let manufacturer = Address::generate(&env);
    let customer = Address::generate(&env);
    let product_id = symbol_short!("STATE789");

    env.ledger().with_mut(|li| li.timestamp = 1000);
    client.register_warranty(&manufacturer, &product_id, &customer, &500);

    let key = DataKey::Warranty(product_id);
    let stored_warranty: WarrantyInfo = env.storage().persistent().get(&key).unwrap();

    assert_eq!(stored_warranty.expires_at, 1500);
    assert!(stored_warranty.is_active);
}

#[test]
fn test_warranty_expiration_edge_case() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, VeriTrustContract);
    let client = VeriTrustContractClient::new(&env, &contract_id);

    let manufacturer = Address::generate(&env);
    let customer = Address::generate(&env);
    let product_id = symbol_short!("EXP000");

    env.ledger().with_mut(|li| li.timestamp = 1000);
    client.register_warranty(&manufacturer, &product_id, &customer, &100);

    // Advance ledger time past expiration
    env.ledger().with_mut(|li| li.timestamp = 1200);

    let is_valid = client.verify_warranty(&product_id);
    assert!(!is_valid);
}

#[test]
fn test_void_warranty() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, VeriTrustContract);
    let client = VeriTrustContractClient::new(&env, &contract_id);

    let manufacturer = Address::generate(&env);
    let customer = Address::generate(&env);
    let product_id = symbol_short!("VOID1");

    client.register_warranty(&manufacturer, &product_id, &customer, &1000);
    client.void_warranty(&manufacturer, &product_id);

    let is_valid = client.verify_warranty(&product_id);
    assert!(!is_valid);
}