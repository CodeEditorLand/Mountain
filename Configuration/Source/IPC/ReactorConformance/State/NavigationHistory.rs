//! # LibraryMountain::IPC::ReactorConformance::State::NavigationHistory: navigation-history reactor checks
//!
//! ## Contract
//!
//! - With `ReactorNavigation`, exercises push, back, forward, boundary, forward
//!   tail truncation, clear and clone sharing through the real
//!   `NavigationHistoryState` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `NavigationHistory` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorNavigation")]
	{
		use crate::{
			ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "NavigationHistory";

		let Push = "NavigationHistory::Push";

		let GoBack = "NavigationHistory::GoBack";

		let GoForward = "NavigationHistory::GoForward";

		let Clear = "NavigationHistory::Clear";

		let CanGoForward = "NavigationHistory::CanGoForward";

		Suite::new(
			"State::NavigationHistory",

			Family,

			vec![
				Verify("pushes-in-order", Push, Family, || {
					let State = NavigationHistoryState::default();

					Run(async {
						assert_eq!(State.GetStack(), Vec::<String>::new());

						State.Push("a".to_string()).await;

						State.Push("b".to_string()).await;

						State.Push("c".to_string()).await;

						assert_eq!(
							State.GetStack(),

							vec![
								"a".to_string(),

								"b".to_string(),

								"c".to_string()
							]
						);

						assert!(State.CanGoBack());

						assert!(!State.CanGoForward());
					});
				}),

				Verify("walks-back-to-start-boundary", GoBack, Family, || {
					let State = NavigationHistoryState::default();

					Run(async {
						assert_eq!(State.GoBack().await, None);

						State.Push("a".to_string()).await;

						State.Push("b".to_string()).await;

						State.Push("c".to_string()).await;

						assert_eq!(State.GoBack().await, Some("b".to_string()));

						assert_eq!(State.GoBack().await, Some("a".to_string()));

						assert_eq!(State.GoBack().await, None);

						assert!(!State.CanGoBack());

						assert!(State.CanGoForward());
					});
				}),

				Verify(
					"walks-forward-to-end-boundary",

					GoForward,

					Family,

					|| {
						let State = NavigationHistoryState::default();

						Run(async {
							assert_eq!(State.GoForward().await, None);

							State.Push("a".to_string()).await;

							State.Push("b".to_string()).await;

							State.Push("c".to_string()).await;

							assert_eq!(
								State.GoBack().await,

								Some("b".to_string())
							);

							assert_eq!(
								State.GoBack().await,

								Some("a".to_string())
							);

							assert_eq!(
								State.GoForward().await,

								Some("b".to_string())
							);

							assert_eq!(
								State.GoForward().await,

								Some("c".to_string())
							);

							assert_eq!(State.GoForward().await, None);

							assert!(!State.CanGoForward());
						});
					},
				),

				Verify("push-truncates-forward-tail", Push, Family, || {
					let State = NavigationHistoryState::default();

					Run(async {
						State.Push("a".to_string()).await;

						State.Push("b".to_string()).await;

						State.Push("c".to_string()).await;

						assert_eq!(State.GoBack().await, Some("b".to_string()));

						State.Push("d".to_string()).await;

						assert_eq!(
							State.GetStack(),

							vec![
								"a".to_string(),

								"b".to_string(),

								"d".to_string()
							]
						);

						assert!(!State.CanGoForward());

						assert_eq!(State.GoForward().await, None);

						assert_eq!(State.GoBack().await, Some("b".to_string()));
					});
				}),

				Verify("clear-empties-history", Clear, Family, || {
					let State = NavigationHistoryState::default();

					Run(async {
						State.Push("a".to_string()).await;

						State.Push("b".to_string()).await;

						State.Clear().await;

						assert!(State.GetStack().is_empty());

						assert!(!State.CanGoBack());

						assert!(!State.CanGoForward());

						assert_eq!(State.GoBack().await, None);
					});
				}),

				Verify("clones-share-history", CanGoForward, Family, || {
					let State = NavigationHistoryState::default();

					Run(async {
						State.Push("a".to_string()).await;

						State.Push("b".to_string()).await;

						let Clone = State.clone();

						Clone.Push("c".to_string()).await;

						assert_eq!(
							State.GetStack(),

							vec![
								"a".to_string(),

								"b".to_string(),

								"c".to_string()
							]
						);

						assert_eq!(State.GoBack().await, Some("b".to_string()));

						assert!(State.CanGoForward());

						assert!(Clone.CanGoForward());
					});
				}),
			],
		)
	}

	#[cfg(not(feature = "ReactorNavigation"))]
	{
		Unsupported(
			"State::NavigationHistory",

			"NavigationHistory",

			"ReactorNavigation",
		)
	}
}
