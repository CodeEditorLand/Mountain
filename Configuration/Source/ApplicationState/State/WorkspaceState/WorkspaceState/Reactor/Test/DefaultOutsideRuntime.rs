//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// No Tokio runtime is active here: `default()` must not spawn a task and
	// synchronous snapshot reads must work.
	assert!(tokio::runtime::Handle::try_current().is_err());

	let State = WorkspaceState::default();

	assert!(!State.GetTrustStatus());

	assert_eq!(State.GetConfigurationPath(), None);

	assert_eq!(State.GetActiveDocumentURI(), None);

	assert!(State.GetWorkSpaceFolders().is_empty());

	let Window = State.GetWindowState();

	assert!(Window.IsFocused);

	assert!(Window.IsActive);

	assert!(!Window.IsFullScreen);
}

use crate::ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState;
