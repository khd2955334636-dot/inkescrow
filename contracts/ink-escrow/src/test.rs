#![cfg(test)]
use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, BytesN, Env,
};

fn setup() -> (Env, InkEscrowClient<'static>, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_addr = sac.address();
    let editor = Address::generate(&env);
    let author = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token_addr).mint(&editor, &10_000_000);
    let cid = env.register(InkEscrow, (token_addr.clone(),));
    let client = InkEscrowClient::new(&env, &cid);
    (env, client, token_addr, editor, author)
}

fn bal(env: &Env, token: &Address, who: &Address) -> i128 {
    token::Client::new(env, token).balance(who)
}

#[test]
fn happy_path_release_and_unlock_split() {
    let (env, client, token_addr, editor, author) = setup();
    let id = client.create_bounty(
        &editor,
        &1_000_000,
        &2_000,
        &8_000,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    client.submit(&id, &author, &BytesN::from_array(&env, &[2u8; 32]), &450);
    client.request_changes(&id);
    client.submit(&id, &author, &BytesN::from_array(&env, &[3u8; 32]), &470);
    client.approve_release(&id, &100_000);
    assert_eq!(bal(&env, &token_addr, &author), 1_000_000);
    // reader unlocks: 80% author / 20% editor
    let reader = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token_addr).mint(&reader, &100_000);
    client.unlock(&id, &reader);
    assert!(client.has_unlocked(&id, &reader));
    assert_eq!(bal(&env, &token_addr, &author), 1_080_000);
    assert_eq!(bal(&env, &token_addr, &editor), 9_000_000 + 20_000);
    // double unlock rejected
    assert!(client.try_unlock(&id, &reader).is_err());
    // double release rejected
    assert!(client.try_approve_release(&id, &1).is_err());
}

#[test]
fn refund_after_deadline_only() {
    let (env, client, token_addr, editor, _author) = setup();
    let id = client.create_bounty(
        &editor,
        &500_000,
        &2_000,
        &8_000,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert!(client.try_refund_expired(&id).is_err());
    env.ledger().set_timestamp(2_001);
    client.refund_expired(&id);
    assert_eq!(bal(&env, &token_addr, &editor), 10_000_000);
    assert!(client.try_refund_expired(&id).is_err());
}

#[test]
fn revision_cap_two() {
    let (env, client, _t, editor, author) = setup();
    let id = client.create_bounty(
        &editor,
        &100,
        &9_999,
        &5_000,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    for i in 0..2u8 {
        client.submit(&id, &author, &BytesN::from_array(&env, &[i; 32]), &100);
        client.request_changes(&id);
    }
    client.submit(&id, &author, &BytesN::from_array(&env, &[9u8; 32]), &100);
    assert!(client.try_request_changes(&id).is_err());
}
