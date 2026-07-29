//! [`MockToken`] — the real `B20AssetToken` holder wired to the two mocked ports.

use base_common_precompiles::B20AssetToken;

use crate::mocks::{MockAssetAccounting, MockPolicyAccounting};

/// The holder the rules drive.
///
/// This is the production [`B20AssetToken`], not a stand-in: the harness substitutes the storage
/// ports it is generic over, so the version dispatch and `Token` wiring under test are the real
/// ones.
pub type MockToken = B20AssetToken<MockAssetAccounting, MockPolicyAccounting>;
