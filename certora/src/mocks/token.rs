//! [`MockToken`] — the real `B20AssetToken` holder wired to the two mocked ports.

use base_common_precompiles::B20AssetToken;

use crate::mocks::{MockAssetAccounting, MockPolicyAccounting};

/// The holder the rules drive.
///
/// The production [`B20AssetToken`], not a stand-in. Only the storage ports it is generic over are
/// substituted, so the version dispatch and `Token` wiring are real.
pub type MockToken = B20AssetToken<MockAssetAccounting, MockPolicyAccounting>;
