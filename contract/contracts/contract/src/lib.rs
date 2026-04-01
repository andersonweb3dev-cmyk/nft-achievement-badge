#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, String, Symbol, symbol_short};

const ISSUER: Symbol = symbol_short!("ISSUER");

#[contract]
pub struct BadgeContract;

#[contractimpl]
impl BadgeContract {
    pub fn init(env: Env, issuer: Address) {
        if env.storage().instance().has(&ISSUER) { panic!("Already initialized"); }
        env.storage().instance().set(&ISSUER, &issuer);
    }

    pub fn issue_badge(env: Env, issuer: Address, student: Address, badge_uri: String) {
        issuer.require_auth();
        let stored_issuer: Address = env.storage().instance().get(&ISSUER).unwrap();
        if issuer != stored_issuer { panic!("Not authorized"); }
        env.storage().persistent().set(&student, &badge_uri);
    }

    pub fn get_badge(env: Env, student: Address) -> String {
        env.storage().persistent().get(&student).unwrap_or(String::from_str(&env, "No badge found"))
    }
}
