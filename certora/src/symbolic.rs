//! Nondeterministic generators for the pre-state a rule starts from.

use alloy_primitives::{Address, B256, U256};
use base_common_precompiles::{B20AssetToken, PolicyVersion};
use cvlr_asserts::cvlr_assume;
use cvlr_nondet::nondet;

use crate::mocks::{Balance, MockAssetAccounting, MockPolicyAccounting, MockToken};

/// Generators for the value types the asset logic operates on.
///
/// `cvlr` implements `Nondet` for machine scalars only, so the alloy types are built from those.
/// Everything stays inside a `u64` to keep the harness tractable — see the crate docs for what
/// that restricts.
#[derive(Debug, Clone, Copy)]
pub struct Symbolic;

impl Symbolic {
    /// Upper bound on every generated balance and amount.
    ///
    /// Half the `u64` range, so any sum of two values is still representable and the model never
    /// truncates a `U256` the logic writes. It also makes the two overflow arms in `transfer_inner`
    /// unreachable — both revert paths, so neither matters to a rule that assumes success.
    pub const MAX_BALANCE: Balance = Balance::MAX >> 1;

    /// Returns a symbolic boolean.
    pub fn bool() -> bool {
        nondet()
    }

    /// Returns a symbolic address from the low `2^64` of the address space.
    ///
    /// Narrower than the real `2^160`, but the transfer path only compares addresses for equality
    /// and against zero. Both stay reachable.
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
    /// Each account in `accounts` gets a symbolic balance and policy membership. Repeats are
    /// folded, so `[from, to]` with `from == to` is well defined.
    pub fn token(accounts: &[Address]) -> MockToken {
        let policy_id = nondet::<u64>();

        let mut accounting = MockAssetAccounting::new(
            Self::address(),
            Self::bool(),                // initialized
            Self::balance(),             // total_supply
            Self::balance(),             // supply_cap
            U256::from(nondet::<u64>()), // paused bitmap
            policy_id,
            Self::balance(), // allowance
        );
        let mut policy = MockPolicyAccounting::new(Self::address(), Self::address());
        for account in accounts {
            accounting.seed_balance(*account, Self::balance());
            policy.seed_member(policy_id, *account, Self::bool());
        }

        B20AssetToken::with_storage_and_policy(accounting, policy, PolicyVersion::V1)
    }
}
