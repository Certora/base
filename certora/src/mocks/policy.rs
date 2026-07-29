//! [`MockPolicyAccounting`] — the policy-registry storage port.
//!
//! `AssetV1` never calls this port directly. It reaches it through
//! [`B20Guards::ensure_policy_type`](base_common_precompiles::B20Guards), which dispatches into
//! [`PolicyRegistryLogic`](base_common_precompiles::PolicyRegistryLogic). That keeps the real
//! authorization logic in the verified path: the only thing modelled here is set membership.

use alloy_primitives::{Address, LogData, U256};
use base_common_precompiles::PolicyAccounting;
use base_precompile_storage::{BasePrecompileError, Result};

use crate::mocks::SymbolicMap;

/// Number of `(policy, account)` pairs the membership model holds.
pub const POLICY_SLOTS: usize = 4;

/// The modelled `(policy_id, account) -> is_member` mapping.
pub type MemberMap = SymbolicMap<(u64, Address), bool, POLICY_SLOTS>;

/// Policy-registry storage port backed by a membership map.
///
/// Membership is nondeterministic but *functional*: the same `(policy_id, account)` reads back the
/// same answer every time. A fresh `nondet()` per call would let a self-transfer be authorized as a
/// sender and rejected as a receiver in the same execution.
#[derive(Debug, Clone, Copy)]
pub struct MockPolicyAccounting {
    address: Address,
    caller: Address,
    members: MemberMap,
}

impl MockPolicyAccounting {
    /// Creates a registry model with an empty membership map.
    pub const fn new(address: Address, caller: Address) -> Self {
        Self { address, caller, members: MemberMap::new((0, Address::ZERO), false) }
    }

    /// Binds `(policy_id, account)` membership in the pre-state.
    pub fn seed_member(&mut self, policy_id: u64, account: Address, is_member: bool) {
        self.members.insert((policy_id, account), is_member);
    }

    /// Reports a slot the harness does not model.
    const fn out_of_model<T>() -> Result<T> {
        Err(BasePrecompileError::UnknownFunctionSelector([0u8; 4]))
    }
}

impl PolicyAccounting for MockPolicyAccounting {
    fn registry_address(&self) -> Address {
        self.address
    }

    fn caller(&self) -> Address {
        self.caller
    }

    fn read_policy_word(&self, _policy_id: u64) -> Result<U256> {
        Self::out_of_model()
    }

    fn write_policy_word(&mut self, _policy_id: u64, _word: U256) -> Result<()> {
        Self::out_of_model()
    }

    fn read_member(&self, policy_id: u64, account: Address) -> Result<bool> {
        Ok(self.members.get((policy_id, account)))
    }

    fn set_member(&mut self, policy_id: u64, account: Address) -> Result<()> {
        self.members.insert((policy_id, account), true);
        Ok(())
    }

    fn delete_member(&mut self, policy_id: u64, account: Address) -> Result<()> {
        self.members.insert((policy_id, account), false);
        Ok(())
    }

    fn read_pending_admin(&self, _policy_id: u64) -> Result<Address> {
        Self::out_of_model()
    }

    fn write_pending_admin(&mut self, _policy_id: u64, _admin: Address) -> Result<()> {
        Self::out_of_model()
    }

    fn delete_pending_admin(&mut self, _policy_id: u64) -> Result<()> {
        Self::out_of_model()
    }

    fn read_next_counter(&self) -> Result<u64> {
        Self::out_of_model()
    }

    fn write_next_counter(&mut self, _counter: u64) -> Result<()> {
        Self::out_of_model()
    }

    fn emit_event(&mut self, _log: LogData) -> Result<()> {
        Ok(())
    }

    fn mark_initialized(&mut self) -> Result<()> {
        Self::out_of_model()
    }
}
