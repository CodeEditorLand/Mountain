//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Test::RoundTrip: test_round_trip_reactor

/// Push three entries, walk back and forward, and hit both ends through the
/// navigation-history reactor.
#[test]
fn test_round_trip_reactor() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = NavigationHistoryState::default();

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoBack().await, None);

		assert_eq!(State.GoForward().await, None);

		assert_eq!(State.GetStack(), Vec::<String>::new());

		State.Push("a".to_string()).await;

		State.Push("b".to_string()).await;

		State.Push("c".to_string()).await;

		assert_eq!(
			State.GetStack(),

			vec!["a".to_string(), "b".to_string(), "c".to_string()]
		);

		assert!(State.CanGoBack());

		assert!(!State.CanGoForward());

		assert_eq!(State.GoForward().await, None);

		assert_eq!(State.GoBack().await, Some("b".to_string()));

		assert!(State.CanGoBack());

		assert!(State.CanGoForward());

		assert_eq!(State.GoForward().await, Some("c".to_string()));

		assert!(!State.CanGoForward());

		assert_eq!(State.GoForward().await, None);

		assert_eq!(State.GoBack().await, Some("b".to_string()));

		assert_eq!(State.GoBack().await, Some("a".to_string()));

		assert_eq!(State.GoBack().await, None);

		assert!(!State.CanGoBack());

		assert!(State.CanGoForward());
	});
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState;
