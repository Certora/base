//! In-solver models of the two driven ports the asset logic talks to.
//!
//! `AssetV1` reaches storage only through [`AssetAccounting`](base_common_precompiles::AssetAccounting)
//! and [`PolicyAccounting`](base_common_precompiles::PolicyAccounting). Replacing just those two
//! traits is enough to run the real logic in the prover — the logic itself is linked unmodified.

mod map;
pub use map::SymbolicMap;

mod asset;
pub use asset::{BALANCE_SLOTS, Balance, BalanceMap, MockAssetAccounting};

mod policy;
pub use policy::{MemberMap, MockPolicyAccounting, POLICY_SLOTS};

mod token;
pub use token::MockToken;
