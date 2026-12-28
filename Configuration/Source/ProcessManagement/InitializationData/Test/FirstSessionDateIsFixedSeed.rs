//! # LibraryMountain::ProcessManagement::InitializationData::Test::FirstSessionDateIsFixedSeed: test
//!
//! ## Contract
//!
//! - Proves the telemetry seed is the fixed 2024-01-01 value that makes the
//!   extension API `env.isNewAppInstall` false.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// The telemetry seed is the fixed 2024-01-01 value that makes the
/// extension API `env.isNewAppInstall` false.
#[test]
fn FirstSessionDateIsFixedSeed() {

	assert_eq!(FirstSessionDate::Const, "2024-01-01T00:00:00.000Z");
}

use crate::ProcessManagement::InitializationData::Identity::FirstSessionDate;
