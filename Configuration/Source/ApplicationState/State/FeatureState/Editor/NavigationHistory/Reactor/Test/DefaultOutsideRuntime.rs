//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn test_default_outside_runtime() {

	// No Tokio runtime is active here: `default()` must not spawn a task and
	// synchronous snapshot reads must work.
	assert!(tokio::runtime::Handle::try_current().is_err());

	let State = NavigationHistoryState::default();

	assert!(!State.CanGoBack());

	assert!(!State.CanGoForward());

	assert_eq!(State.GetStack(), Vec::<String>::new());

	// Cloning shares the not-yet-started handle and snapshot; it spawns
	// nothing either.
	let Clone = State.clone();

	assert!(!Clone.CanGoBack());

	assert!(!Clone.CanGoForward());

	assert_eq!(Clone.GetStack(), Vec::<String>::new());
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState;
