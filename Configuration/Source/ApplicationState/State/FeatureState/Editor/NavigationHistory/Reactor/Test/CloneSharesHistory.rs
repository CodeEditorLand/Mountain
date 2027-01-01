//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Test::CloneSharesHistory: test_clone_shares_history_reactor

/// Clones share the same handle, snapshot and actor.
#[test]
fn test_clone_shares_history_reactor() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = NavigationHistoryState::default();

		let Clone = State.clone();

		Clone.Push("a".to_string()).await;

		Clone.Push("b".to_string()).await;

		assert_eq!(State.GetStack(), vec!["a".to_string(), "b".to_string()]);

		assert_eq!(State.GoBack().await, Some("a".to_string()));

		assert!(!State.CanGoBack());

		assert!(State.CanGoForward());

		assert_eq!(Clone.GoForward().await, Some("b".to_string()));

		assert!(Clone.CanGoBack());

		assert!(!Clone.CanGoForward());
	});
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState;
