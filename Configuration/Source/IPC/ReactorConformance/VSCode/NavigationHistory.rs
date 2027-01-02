//! # LibraryMountain::IPC::ReactorConformance::VSCode::NavigationHistory: VS Code back/forward history oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::NavigationHistory`.
//! - With `ReactorNavigation`, exercises the real `NavigationHistoryState`
//!   stack against expectations copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/history/
//!   test/browser/historyService.test.ts` (`back / forward` cases, cited per
//!   check).
//! - Without `ReactorNavigation`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `HistoryService` tracks editor groups, selections, recently
//!   closed editors and file operations. Mountain's history state is a URI
//!   stack with one cursor, so those editor-model behaviours live outside this
//!   suite.
//! - VS Code's editor navigation stack does not treat re-opening the same
//!   editor as a new history stop (`historyService.test.ts:395-397`); Mountain
//!   pushes every call. This suite only pushes distinct navigation events as
//!   the cited tests do.
//! - Each check uses a fresh `NavigationHistoryState::default()`.

/// Builds the `VSCode::NavigationHistory` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::NavigationHistory";

	#[cfg(feature = "ReactorNavigation")]
	{
		use crate::{
			ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Stack = "VSCode::NavigationHistory::Stack";

		let Index = "file:///path/index.txt";

		let Other = "file:///path/other.html";

		let Bar1 = "foo://bar1";

		let Bar2 = "foo://bar2";

		let mut Checks: Vec<Check> = Vec::new();

		// Oracle: historyService.test.ts:86-102 (`back / forward: basics`:
		// opening bar1 then bar2 makes bar1 reachable by goBack and bar2 again
		// reachable by goForward).
		Checks.push(Verify("back-and-forward-basics", Stack, Family, || {
			let State = NavigationHistoryState::default();

			Run(async {
				assert!(!State.CanGoBack());

				assert!(!State.CanGoForward());

				State.Push(Bar1.to_string()).await;

				State.Push(Bar2.to_string()).await;

				assert_eq!(
					State.GetStack(),
					vec![Bar1.to_string(), Bar2.to_string()]
				);

				assert!(State.CanGoBack());

				assert!(!State.CanGoForward());

				assert_eq!(State.GoBack().await, Some(Bar1.to_string()));

				assert_eq!(State.GoForward().await, Some(Bar2.to_string()));
			});
		}));

		// Oracle: historyService.test.ts:104-150 (`back / forward: is editor
		// group aware`: the navigation sequence index.txt in pane 1, index.txt
		// in pane 2, other.html in pane 2; two goBack calls return index.txt
		// each time and two goForward calls return index.txt then other.html).
		Checks.push(Verify(
			"group-aware-back-forward-sequence",
			Stack,
			Family,
			|| {
				let State = NavigationHistoryState::default();

				Run(async {
					State.Push(Index.to_string()).await;

					State.Push(Index.to_string()).await;

					State.Push(Other.to_string()).await;

					assert_eq!(
						State.GetStack(),
						vec![
							Index.to_string(),
							Index.to_string(),
							Other.to_string()
						]
					);

					assert_eq!(State.GoBack().await, Some(Index.to_string()));

					assert_eq!(State.GoBack().await, Some(Index.to_string()));

					assert!(!State.CanGoBack());

					assert!(State.CanGoForward());

					assert_eq!(
						State.GoForward().await,
						Some(Index.to_string())
					);

					assert_eq!(
						State.GoForward().await,
						Some(Other.to_string())
					);

					assert!(!State.CanGoForward());

					assert_eq!(State.GoForward().await, None);
				});
			},
		));

		// Oracle: historyService.test.ts:371-434 (`back / forward: editor
		// navigation stack - navigation`: a fresh stack can go neither back nor
		// forward; after one navigation it still cannot go back; after a second
		// navigation canGoBack is true and goBack flips to canGoForward, while
		// goForward flips back).
		Checks.push(Verify("bounds-at-both-ends", Stack, Family, || {
			let State = NavigationHistoryState::default();

			Run(async {
				assert_eq!(State.GoBack().await, None);

				assert_eq!(State.GoForward().await, None);

				State.Push(Index.to_string()).await;

				assert!(!State.CanGoBack());

				assert!(!State.CanGoForward());

				assert_eq!(State.GoBack().await, None);

				assert_eq!(State.GoForward().await, None);

				assert_eq!(State.GetStack(), vec![Index.to_string()]);

				State.Push(Other.to_string()).await;

				assert!(State.CanGoBack());

				assert!(!State.CanGoForward());

				assert_eq!(State.GoBack().await, Some(Index.to_string()));

				assert!(!State.CanGoBack());

				assert!(State.CanGoForward());

				assert_eq!(State.GoBack().await, None);

				assert!(!State.CanGoBack());

				assert_eq!(State.GoForward().await, Some(Other.to_string()));

				assert!(State.CanGoBack());

				assert!(!State.CanGoForward());

				assert_eq!(State.GoForward().await, None);

				assert!(!State.CanGoForward());
			});
		}));

		// Oracle: historyService.test.ts:451-459 (`clear` empties the stack so
		// canGoBack is false, and the first navigation after clear still cannot
		// go back while the second makes canGoBack true).
		Checks.push(Verify("clear-empties-stack", Stack, Family, || {
			let State = NavigationHistoryState::default();

			Run(async {
				State.Push(Index.to_string()).await;

				State.Push(Other.to_string()).await;

				assert!(State.CanGoBack());

				State.Clear().await;

				assert!(State.GetStack().is_empty());

				assert!(!State.CanGoBack());

				assert!(!State.CanGoForward());

				assert_eq!(State.GoBack().await, None);

				assert_eq!(State.GoForward().await, None);

				State.Push(Index.to_string()).await;

				assert!(!State.CanGoBack());

				assert_eq!(State.GetStack(), vec![Index.to_string()]);

				State.Push(Other.to_string()).await;

				assert!(State.CanGoBack());

				assert_eq!(State.GoBack().await, Some(Index.to_string()));
			});
		}));

		Suite::new("VSCode::NavigationHistory", Family, Checks)
	}

	#[cfg(not(feature = "ReactorNavigation"))]
	{
		Suite::new(
			"VSCode::NavigationHistory",
			Family,
			vec![Check::Unsupported(
				"VSCode::NavigationHistory::Stack/feature-off",
				"VSCode::NavigationHistory::Stack",
				Family,
				"ReactorNavigation not compiled: no navigation-history state reactor is available to exercise",
			)],
		)
	}
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
