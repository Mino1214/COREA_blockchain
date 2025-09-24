// state.rs
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

pub const DECIMALS: u32 = 8;
pub const MICRO: u128 = 100_000_000; // 1.00000000

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountState {
    pub height: u64,
    pub balances: HashMap<String, u128>, // address -> balance (micro-units)
}

impl AccountState {
    pub fn get(&self, a: &str) -> u128 { *self.balances.get(a).unwrap_or(&0) }
    pub fn credit(&mut self, a: &str, v: u128) { *self.balances.entry(a.to_string()).or_default() += v; }
    pub fn debit(&mut self, a: &str, v: u128) -> bool {
        let bal = self.balances.entry(a.to_string()).or_default();
        if *bal < v { return false; }
        *bal -= v; true
    }
}