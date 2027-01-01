//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Test::PushTruncatesForwardTail: test_push_truncates_forward_tail_reactor

/// Pushing after going back drops the forward tail through the
/// navigation-history reactor.
#[test]
fn test_push_truncates_forward_tail_reactor() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = NavigationHistoryState::default();

		State.Push("a".to_string()).await;

		State.Push("b".to_string()).await;

		State.Push("c".to_string()).await;

		assert_eq!(State.GoBack().await, Some("b".to_string()));

		assert_eq!(State.GoBack().await, Some("a".to_string()));

		State.Push("d".to_string()).await;

		assert_eq!(State.GetStack(), vec!["a".to_string(), "d".to_string()]);

		assert!(!State.CanGoForward());

		assert_eq!(State.GoForward().await, None);

		assert!(State.CanGoBack());

		assert_eq!(State.GoBack().await, Some("a".to_string()));
	});
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState;
