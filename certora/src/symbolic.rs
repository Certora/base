//! Nondeterministic generators for the pre-state a rule starts from.

use alloy_primitives::{Address, B256, U256};
use base_common_precompiles::{B20AssetToken, PolicyVersion};
use cvlr_asserts::cvlr_assume;
use cvlr_nondet::nondet;

use crate::mocks::{Balance, MockAssetAccounting, MockPolicyAccounting, MockToken};

/// Generators for symbolic values of the types the asset logic operates on.
///
/// `cvlr` implements `Nondet` for the machine scalars only, so the alloy value types are built up
/// from those here. Both generators deliberately stay inside a `u64`, which is what makes the
/// harness tractable — see the crate-level documentation for what that restricts.
#[derive(Debug, Clone, Copy)]
pub struct Symbolic;

impl Symbolic {
    /// Upper bound on every generated balance and amount.
    ///
    /// Half the `u64` range, so that any sum of two generated values is still representable. That
    /// bound is what lets the model narrow the logic's `U256` writes without ever having to prune
    /// an execution *inside* `transfer` — no reachable path is silently dropped.
    pub const MAX_BALANCE: Balance = Balance::MAX >> 1;

    /// Returns a symbolic boolean.
    pub fn bool() -> bool {
        nondet()
    }

    /// Returns a symbolic address drawn from the low `2^64` of the address space.
    ///
    /// Narrower than the real `2^160`, but the transfer path only ever compares addresses for
    /// equality and against zero, and both remain reachable.
    pub fn address() -> Address {
        Address::from_word(B256::from(U256::from(nondet::<u64>())))
    }

    /// Returns a symbolic balance bounded by [`Self::MAX_BALANCE`].
    pub fn balance() -> Balance {
        let value: Balance = nondet();
        cvlr_assume!(value <= Self::MAX_BALANCE);
        value
    }

    /// Builds a token whose pre-state is symbolic on every slot the transfer path reads.
    ///
    /// `accounts` lists the accounts the operation will touch; each gets a symbolic balance and a
    /// symbolic policy membership. Repeats are folded, so passing `[from, to]` with `from == to` is
    /// well defined.
    pub fn token(accounts: &[Address]) -> MockToken {
        let policy_id = nondet::<u64>();

        let mut accounting = MockAssetAccounting::new(
            Self::address(),
            Self::bool(),                  // initialized
            Self::balance(),               // total_supply
            Self::balance(),               // supply_cap
            U256::from(nondet::<u64>()),   // paused bitmap
            policy_id,
            Self::balance(),               // allowance
        );
        let mut policy = MockPolicyAccounting::new(Self::address(), Self::address());
        for account in accounts {
            accounting.seed_balance(*account, Self::balance());
            policy.seed_member(policy_id, *account, Self::bool());
        }

        B20AssetToken::with_storage_and_policy(accounting, policy, PolicyVersion::V1)
    }
}
