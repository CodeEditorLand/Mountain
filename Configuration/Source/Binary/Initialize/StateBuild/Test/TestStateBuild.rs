//! # LibraryMountain::Binary::Initialize::StateBuild::Test::TestStateBuild: default minimal state
//!
//! ## Contract
//!
//! - `MUST` prove `BuildMinimal::Fn(())` yields the `NO_WORKSPACE` identifier
//!   and no workspace memento path.

// `BuildMinimal` deliberately ignores its handle: the minimal state is
// the default state and needs no Tauri runtime. Passing a unit value here
// exercises that contract without an integration-test AppHandle.
/// Proves `BuildMinimal(())` yields the default workspace identifier and no
/// workspace memento path.
#[test]
fn Fn() {
	let state = BuildMinimal::Fn(()).expect("minimal state should build");

	assert_eq!(
		state
			.GetWorkSpaceIdentifier()
			.expect("workspace identifier resolves"),
		"NO_WORKSPACE"
	);

	assert!(state.WorkSpaceMementoPath.lock().is_none());
}

use super::super::BuildMinimal;
