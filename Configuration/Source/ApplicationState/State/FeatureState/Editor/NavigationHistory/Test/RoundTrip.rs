//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::RoundTrip: test_round_trip

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct as NavigationHistoryState;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::AssertInvariant::Fn as AssertInvariant;

/// Push three entries, walk back and forward, and hit both ends.
#[test]
fn test_round_trip() {
	let State = NavigationHistoryState::default();

	assert!(!State.CanGoBack());

	assert!(!State.CanGoForward());

	assert_eq!(State.GoBack(), None);

	assert_eq!(State.GoForward(), None);

	assert_eq!(State.GetStack(), Vec::<String>::new());

	AssertInvariant(&State);

	State.Push("a".to_string());

	State.Push("b".to_string());

	State.Push("c".to_string());

	assert_eq!(
		State.GetStack(),
		vec!["a".to_string(), "b".to_string(), "c".to_string()]
	);

	assert!(State.CanGoBack());

	assert!(!State.CanGoForward());

	assert_eq!(State.GoForward(), None);

	AssertInvariant(&State);

	assert_eq!(State.GoBack(), Some("b".to_string()));

	assert!(State.CanGoBack());

	assert!(State.CanGoForward());

	AssertInvariant(&State);

	assert_eq!(State.GoForward(), Some("c".to_string()));

	assert!(!State.CanGoForward());

	assert_eq!(State.GoForward(), None);

	assert_eq!(State.GoBack(), Some("b".to_string()));

	assert_eq!(State.GoBack(), Some("a".to_string()));

	assert_eq!(State.GoBack(), None);

	assert!(!State.CanGoBack());

	assert!(State.CanGoForward());

	AssertInvariant(&State);
}
