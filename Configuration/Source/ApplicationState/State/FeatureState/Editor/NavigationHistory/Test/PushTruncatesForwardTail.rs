//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::PushTruncatesForwardTail: test_push_truncates_forward_tail

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct as NavigationHistoryState;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::AssertInvariant::Fn as AssertInvariant;

/// Pushing after going back drops the forward tail.
#[test]
fn test_push_truncates_forward_tail() {
	let State = NavigationHistoryState::default();

	State.Push("a".to_string());

	State.Push("b".to_string());

	State.Push("c".to_string());

	assert_eq!(State.GoBack(), Some("b".to_string()));

	assert_eq!(State.GoBack(), Some("a".to_string()));

	State.Push("d".to_string());

	assert_eq!(State.GetStack(), vec!["a".to_string(), "d".to_string()]);

	assert!(!State.CanGoForward());

	assert_eq!(State.GoForward(), None);

	assert!(State.CanGoBack());

	assert_eq!(State.GoBack(), Some("a".to_string()));

	AssertInvariant(&State);
}
