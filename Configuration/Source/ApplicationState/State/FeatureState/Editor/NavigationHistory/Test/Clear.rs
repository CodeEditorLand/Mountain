//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::Clear: test_clear

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct as NavigationHistoryState;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::AssertInvariant::Fn as AssertInvariant;

/// Clearing empties the stack and resets the cursor; pushing works again.
#[test]
fn test_clear() {
	let State = NavigationHistoryState::default();

	State.Push("a".to_string());

	State.Push("b".to_string());

	assert_eq!(State.GoBack(), Some("a".to_string()));

	State.Clear();

	assert_eq!(State.GetStack(), Vec::<String>::new());

	assert!(!State.CanGoBack());

	assert!(!State.CanGoForward());

	assert_eq!(State.GoBack(), None);

	assert_eq!(State.GoForward(), None);

	AssertInvariant(&State);

	State.Push("c".to_string());

	assert_eq!(State.GetStack(), vec!["c".to_string()]);

	assert!(!State.CanGoBack());

	assert!(!State.CanGoForward());

	assert_eq!(State.GoBack(), None);

	AssertInvariant(&State);
}
