//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::CloneSharesHistory: test_clone_shares_history

/// Clones share the same locked history.
#[test]
fn test_clone_shares_history() {
	let State = NavigationHistoryState::default();

	let Clone = State.clone();

	Clone.Push("a".to_string());

	Clone.Push("b".to_string());

	assert_eq!(State.GetStack(), vec!["a".to_string(), "b".to_string()]);

	assert_eq!(State.GoBack(), Some("a".to_string()));

	assert_eq!(Clone.GoForward(), Some("b".to_string()));

	AssertInvariant(&State);
}

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct as NavigationHistoryState;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::AssertInvariant::Fn as AssertInvariant;
