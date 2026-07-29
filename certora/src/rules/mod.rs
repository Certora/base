//! Verification rules for the asset B-20 precompile logic.

mod transfer;
pub use transfer::{
    TransferRules, rule_self_transfer_preserves_balance, rule_transfer_conserves_total,
    rule_transfer_credits_receiver, rule_transfer_debits_sender,
};
