//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Test::Clear: test_clear_reactor

/// Clearing through the navigation-history reactor empties the stack and
/// resets the cursor; pushing works again.
#[test]
fn test_clear_reactor() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = NavigationHistoryState::default();

		State.Push("a".to_string()).await;

		State.Push("b".to_string()).await;

		assert_eq!(State.GoBack().await, Some("a".to_string()));

		State.Clear().await;

		assert_eq!(State.GetStack(), Vec::<String>::new());

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoBack().await, None);

		assert_eq!(State.GoForward().await, None);

		State.Push("c".to_string()).await;

		assert_eq!(State.GetStack(), vec!["c".to_string()]);

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoBack().await, None);
	});
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState;
