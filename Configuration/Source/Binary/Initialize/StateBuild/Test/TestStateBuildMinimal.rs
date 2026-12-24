//! # LibraryMountain::Binary::Initialize::StateBuild::Test::TestStateBuildMinimal: minimal state paths
//!
//! ## Contract
//!
//! - `MUST` prove `BuildMinimal::Fn(0_u8)` yields an empty global memento path
//!   and the `NO_WORKSPACE` identifier.

use super::super::BuildMinimal;

/// Proves `BuildMinimal(0_u8)` yields an empty global memento path and the
/// default workspace identifier.
#[test]
fn Fn() {
	let state = BuildMinimal::Fn(0_u8).expect("minimal state should build");

	assert!(state.GlobalMementoPath.lock().as_os_str().is_empty());

	assert_eq!(
		state
			.GetWorkSpaceIdentifier()
			.expect("workspace identifier resolves"),
		"NO_WORKSPACE"
	);
}
