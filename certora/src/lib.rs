#![doc = include_str!("../README.md")]
#![cfg_attr(target_arch = "wasm32", no_std)]

extern crate alloc;

mod runtime;
pub use runtime::BumpAllocator;

mod symbolic;
pub use symbolic::Symbolic;

mod mocks;
pub use mocks::{
    BALANCE_SLOTS, Balance, BalanceMap, MemberMap, MockAssetAccounting, MockPolicyAccounting,
    MockToken, POLICY_SLOTS, SymbolicMap,
};

mod rules;
pub use rules::{
    TransferRules, rule_self_transfer_preserves_balance, rule_transfer_conserves_total,
    rule_transfer_credits_receiver, rule_transfer_debits_sender,
};
