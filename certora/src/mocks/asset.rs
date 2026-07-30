//! [`MockAssetAccounting`] — the token storage port, modelled at `u64` width.

use alloc::string::String;

use alloy_primitives::{Address, B256, LogData, U256};
use base_common_precompiles::{AssetAccounting, TokenAccounting};
use base_precompile_storage::{BasePrecompileError, Result};
use cvlr_asserts::cvlr_assert;

use crate::mocks::SymbolicMap;

/// Width of the modelled balance space.
///
/// `U256` is four limbs, so every add and compare is a carry chain across four words. `u64` is
/// native for the solver. Widening is a one-line change: `u128` covers the real
/// `B20_MAX_SUPPLY_CAP` of `2^128 - 1`.
pub type Balance = u64;

/// Number of distinct accounts the balance model holds.
///
/// `transfer` touches at most two, so two would be exact. The spare pair leaves room for
/// multi-account operations.
pub const BALANCE_SLOTS: usize = 4;

/// The modelled `account -> balance` mapping.
pub type BalanceMap = SymbolicMap<Address, Balance, BALANCE_SLOTS>;

/// Token storage port backed by [`SymbolicMap`]s and scalar ghost state.
///
/// Only the slots `transfer` reaches carry a model: balances, the pause bitmap, and the policy id.
/// Everything else returns a fixed value or `out_of_model`.
///
/// `out_of_model` is an `Err`, so reading an unmodelled slot reverts the operation and the
/// `cvlr_assume!(result.is_ok())` each rule ends in drops that path. Such a read is invisible,
/// not a failure: rules for `mint`, `burn`, `transfer_from`, or `permit` would pass vacuously.
#[derive(Debug, Clone, Copy)]
pub struct MockAssetAccounting {
    address: Address,
    initialized: bool,
    balances: BalanceMap,
    total_supply: Balance,
    supply_cap: Balance,
    paused: U256,
    policy_id: u64,
    allowance: Balance,
    events: usize,
}

impl MockAssetAccounting {
    /// Creates a storage model with an empty balance map.
    ///
    /// Every scalar slot is a parameter rather than a default, so [`Symbolic`](crate::Symbolic) can
    /// make each one nondeterministic. A default would silently narrow the state space instead of
    /// failing: zero `allowance` or `total_supply` makes `transfer_from` and `burn` almost always
    /// revert.
    pub const fn new(
        address: Address,
        initialized: bool,
        total_supply: Balance,
        supply_cap: Balance,
        paused: U256,
        policy_id: u64,
        allowance: Balance,
    ) -> Self {
        Self {
            address,
            initialized,
            balances: BalanceMap::new(Address::ZERO, 0),
            total_supply,
            supply_cap,
            paused,
            policy_id,
            allowance,
            events: 0,
        }
    }

    /// Binds `account` to `balance` in the pre-state.
    pub fn seed_balance(&mut self, account: Address, balance: Balance) {
        self.balances.insert(account, balance);
    }

    /// Returns the modelled balance of `account` without going through the trait.
    ///
    /// Rules read the pre- and post-state through this, so a property is stated against ghost state
    /// rather than another call into the code under test.
    pub fn balance(&self, account: Address) -> Balance {
        self.balances.get(account)
    }

    /// Returns the policy id every scope resolves to.
    ///
    /// One id is shared across scopes. `is_authorized` keys on `(policy_id, account)`, so the
    /// sender and receiver checks stay independent, the only distinction the transfer path draws.
    pub const fn policy_id(&self) -> u64 {
        self.policy_id
    }

    /// Returns how many events the logic has emitted.
    pub const fn events(&self) -> usize {
        self.events
    }

    /// Narrows a `U256` written by the logic back into the modelled width.
    ///
    /// Inputs are all below `Balance::MAX / 2`, so every sum is representable and the assert never
    /// fires. It would only fire on paths that still succeed anyway — see [`SymbolicMap`].
    fn narrow(value: U256) -> Balance {
        cvlr_assert!(value <= U256::from(Balance::MAX));
        value.as_limbs()[0]
    }

    /// Returns an `Err` for a slot the harness does not model. See the type docs.
    const fn out_of_model<T>() -> Result<T> {
        Err(BasePrecompileError::UnknownFunctionSelector([0u8; 4]))
    }
}

impl TokenAccounting for MockAssetAccounting {
    fn token_address(&self) -> Address {
        self.address
    }

    fn is_initialized(&self) -> Result<bool> {
        Ok(self.initialized)
    }

    fn balance_of(&self, account: Address) -> Result<U256> {
        Ok(U256::from(self.balances.get(account)))
    }

    fn set_balance(&mut self, account: Address, balance: U256) -> Result<()> {
        self.balances.insert(account, Self::narrow(balance));
        Ok(())
    }

    fn allowance(&self, _owner: Address, _spender: Address) -> Result<U256> {
        Ok(U256::from(self.allowance))
    }

    fn set_allowance(&mut self, _owner: Address, _spender: Address, amount: U256) -> Result<()> {
        self.allowance = Self::narrow(amount);
        Ok(())
    }

    fn total_supply(&self) -> Result<U256> {
        Ok(U256::from(self.total_supply))
    }

    fn set_total_supply(&mut self, supply: U256) -> Result<()> {
        self.total_supply = Self::narrow(supply);
        Ok(())
    }

    fn supply_cap(&self) -> Result<U256> {
        Ok(U256::from(self.supply_cap))
    }

    fn set_supply_cap(&mut self, cap: U256) -> Result<()> {
        self.supply_cap = Self::narrow(cap);
        Ok(())
    }

    fn name(&self) -> Result<String> {
        Self::out_of_model()
    }

    fn set_name(&mut self, _name: String) -> Result<()> {
        Self::out_of_model()
    }

    fn symbol(&self) -> Result<String> {
        Self::out_of_model()
    }

    fn set_symbol(&mut self, _symbol: String) -> Result<()> {
        Self::out_of_model()
    }

    fn decimals(&self) -> Result<u8> {
        Self::out_of_model()
    }

    fn paused(&self) -> Result<U256> {
        Ok(self.paused)
    }

    fn set_paused(&mut self, vectors: U256) -> Result<()> {
        self.paused = vectors;
        Ok(())
    }

    fn nonce(&self, _owner: Address) -> Result<U256> {
        Self::out_of_model()
    }

    fn increment_nonce(&mut self, _owner: Address) -> Result<()> {
        Self::out_of_model()
    }

    fn contract_uri(&self) -> Result<String> {
        Self::out_of_model()
    }

    fn set_contract_uri(&mut self, _uri: String) -> Result<()> {
        Self::out_of_model()
    }

    fn has_role(&self, _role: B256, _account: Address) -> Result<bool> {
        Self::out_of_model()
    }

    fn set_role(&mut self, _role: B256, _account: Address, _enabled: bool) -> Result<()> {
        Self::out_of_model()
    }

    fn role_member_count(&self, _role: B256) -> Result<U256> {
        Self::out_of_model()
    }

    fn set_role_member_count(&mut self, _role: B256, _count: U256) -> Result<()> {
        Self::out_of_model()
    }

    fn role_admin(&self, _role: B256) -> Result<B256> {
        Self::out_of_model()
    }

    fn set_role_admin(&mut self, _role: B256, _admin_role: B256) -> Result<()> {
        Self::out_of_model()
    }

    fn policy_id(&self, _policy_scope: B256) -> Result<u64> {
        Ok(self.policy_id)
    }

    fn set_policy_id(&mut self, _policy_scope: B256, policy_id: u64) -> Result<()> {
        self.policy_id = policy_id;
        Ok(())
    }

    fn emit_event(&mut self, _log: LogData) -> Result<()> {
        self.events += 1;
        Ok(())
    }
}

impl AssetAccounting for MockAssetAccounting {
    fn multiplier(&self) -> Result<U256> {
        Self::out_of_model()
    }

    fn set_multiplier(&mut self, _multiplier: U256) -> Result<()> {
        Self::out_of_model()
    }

    fn extra_metadata(&self, _key: &str) -> Result<String> {
        Self::out_of_model()
    }

    fn set_extra_metadata_value(&mut self, _key: &str, _value: String) -> Result<()> {
        Self::out_of_model()
    }

    fn is_announcement_id_used(&self, _id: &str) -> Result<bool> {
        Self::out_of_model()
    }

    fn mark_announcement_id_used(&mut self, _id: &str) -> Result<()> {
        Self::out_of_model()
    }

    fn decimals(&self) -> Result<u8> {
        Self::out_of_model()
    }
}
