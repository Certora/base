//! Rules for [`AssetV1::transfer`].
//!
//! Every rule assumes the call succeeded. None of `transfer`'s revert paths writes state, so a
//! balance property has content only on the success path.
//!
//! Balances are read from ghost state, not through `Asset::balance_of`, so a property is anchored
//! to what the logic wrote rather than to a second call into the code under test. The two agree:
//! `balanceOf` forwards to `TokenAccounting::balance_of`, the slot `transfer` writes.

use alloy_primitives::{Address, U256};
use base_common_precompiles::{Asset, AssetV1, Token};
use cvlr_asserts::{cvlr_assert, cvlr_assume};

use crate::{mocks::Balance, mocks::MockToken, symbolic::Symbolic};

/// Property bodies for `transfer`.
///
/// Each takes its inputs rather than drawing them, so the rules below are just a draw and a
/// property.
#[derive(Debug, Clone, Copy)]
pub struct TransferRules;

impl TransferRules {
    /// A successful transfer credits the receiver by exactly `amount`.
    pub fn credits_receiver(
        token: &mut MockToken,
        from: Address,
        to: Address,
        amount: Balance,
        privileged: bool,
    ) {
        cvlr_assume!(from != to);

        let before = token.accounting().balance(to);
        let result = AssetV1.transfer(token, from, to, U256::from(amount), privileged);
        cvlr_assume!(result.is_ok());

        cvlr_assert!(token.accounting().balance(to) == before + amount);
    }

    /// A successful transfer debits the sender by exactly `amount`.
    ///
    /// Stated as an addition so the property never subtracts; an underflow here would be a harness
    /// artefact, not a finding.
    pub fn debits_sender(
        token: &mut MockToken,
        from: Address,
        to: Address,
        amount: Balance,
        privileged: bool,
    ) {
        cvlr_assume!(from != to);

        let before = token.accounting().balance(from);
        let result = AssetV1.transfer(token, from, to, U256::from(amount), privileged);
        cvlr_assume!(result.is_ok());

        cvlr_assert!(before == token.accounting().balance(from) + amount);
    }

    /// A successful transfer moves value without creating or destroying it.
    pub fn conserves_total(
        token: &mut MockToken,
        from: Address,
        to: Address,
        amount: Balance,
        privileged: bool,
    ) {
        cvlr_assume!(from != to);

        let before = token.accounting().balance(from) + token.accounting().balance(to);
        let result = AssetV1.transfer(token, from, to, U256::from(amount), privileged);
        cvlr_assume!(result.is_ok());

        let after = token.accounting().balance(from) + token.accounting().balance(to);
        cvlr_assert!(before == after);
    }

    /// A successful transfer to self leaves the balance untouched.
    ///
    /// The case the three rules above exclude. `transfer_inner` writes the debit and credit to the
    /// same slot, so the credit lands on the already-debited value.
    pub fn self_transfer_is_identity(
        token: &mut MockToken,
        account: Address,
        amount: Balance,
        privileged: bool,
    ) {
        let before = token.accounting().balance(account);
        let result = AssetV1.transfer(token, account, account, U256::from(amount), privileged);
        cvlr_assume!(result.is_ok());

        cvlr_assert!(token.accounting().balance(account) == before);
    }
}

/// `balanceOf(to)` grows by exactly `amount`.
#[unsafe(no_mangle)]
pub extern "C" fn rule_transfer_credits_receiver() {
    let from = Symbolic::address();
    let to = Symbolic::address();
    let mut token = Symbolic::token(&[from, to]);

    TransferRules::credits_receiver(&mut token, from, to, Symbolic::balance(), Symbolic::bool());
}

/// `balanceOf(from)` shrinks by exactly `amount`.
#[unsafe(no_mangle)]
pub extern "C" fn rule_transfer_debits_sender() {
    let from = Symbolic::address();
    let to = Symbolic::address();
    let mut token = Symbolic::token(&[from, to]);

    TransferRules::debits_sender(&mut token, from, to, Symbolic::balance(), Symbolic::bool());
}

/// The sender and receiver balances sum to the same value before and after.
#[unsafe(no_mangle)]
pub extern "C" fn rule_transfer_conserves_total() {
    let from = Symbolic::address();
    let to = Symbolic::address();
    let mut token = Symbolic::token(&[from, to]);

    TransferRules::conserves_total(&mut token, from, to, Symbolic::balance(), Symbolic::bool());
}

/// Transferring to self is a no-op.
#[unsafe(no_mangle)]
pub extern "C" fn rule_self_transfer_preserves_balance() {
    let account = Symbolic::address();
    let mut token = Symbolic::token(&[account]);

    TransferRules::self_transfer_is_identity(
        &mut token,
        account,
        Symbolic::balance(),
        Symbolic::bool(),
    );
}
