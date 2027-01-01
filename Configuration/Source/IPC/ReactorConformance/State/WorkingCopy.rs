//! # LibraryMountain::IPC::ReactorConformance::State::WorkingCopy: dirty working-copy reactor checks
//!
//! ## Contract
//!
//! - With `ReactorDocuments`, exercises dirty marking/cleaning, idempotence,
//!   absent-URI no-ops, the dirty listing and clone sharing through the real
//!   `WorkingCopy` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `WorkingCopy` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorDocuments")]
	{
		use crate::{
			ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy as WorkingCopy,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "WorkingCopy";

		let SetDirty = "WorkingCopy::SetDirty";

		let GetAllDirty = "WorkingCopy::GetAllDirty";

		Suite::new(
			"State::WorkingCopy",

			Family,

			vec![
				Verify("mark-clean-and-idempotence", SetDirty, Family, || {
					let State = WorkingCopy::default();

					assert_eq!(State.GetDirtyCount(), 0);

					assert!(!State.IsDirty("file:///a.rs"));

					Run(async {
						State.SetDirty("file:///a.rs", true).await;

						assert!(State.IsDirty("file:///a.rs"));

						assert_eq!(State.GetDirtyCount(), 1);

						// Marking an already dirty URI dirty again is
						// idempotent.
						State.SetDirty("file:///a.rs", true).await;

						assert_eq!(State.GetDirtyCount(), 1);

						State.SetDirty("file:///b.rs", true).await;

						assert_eq!(State.GetDirtyCount(), 2);

						State.SetDirty("file:///a.rs", false).await;

						assert!(!State.IsDirty("file:///a.rs"));

						assert!(State.IsDirty("file:///b.rs"));

						assert_eq!(State.GetDirtyCount(), 1);

						// Cleaning an already clean or absent URI is a no-op.
						State.SetDirty("file:///a.rs", false).await;

						State.SetDirty("file:///absent.rs", false).await;

						assert_eq!(State.GetDirtyCount(), 1);

						assert_eq!(
							State.GetAllDirty(),

							vec!["file:///b.rs".to_string()]
						);
					});
				}),

				Verify(
					"listing-reflects-dirty-set",

					GetAllDirty,

					Family,

					|| {
						let State = WorkingCopy::default();

						Run(async {
							State.SetDirty("file:///b.rs", true).await;

							State.SetDirty("file:///a.rs", true).await;

							let mut Dirty = State.GetAllDirty();

							Dirty.sort();

							assert_eq!(
								Dirty,

								vec![
									"file:///a.rs".to_string(),

									"file:///b.rs".to_string()
								]
							);

							assert_eq!(State.GetDirtyCount(), Dirty.len());
						});
					},
				),

				Verify("clones-share-dirty-set", SetDirty, Family, || {
					let State = WorkingCopy::default();

					Run(async {
						let Clone = State.clone();

						Clone.SetDirty("file:///c.rs", true).await;

						assert!(State.IsDirty("file:///c.rs"));

						assert_eq!(State.GetDirtyCount(), 1);

						State.SetDirty("file:///c.rs", false).await;

						assert_eq!(State.GetDirtyCount(), 0);

						assert!(!Clone.IsDirty("file:///c.rs"));
					});
				}),

				Verify(
					"fresh-instances-are-isolated",

					SetDirty,

					Family,

					|| {
						let First = WorkingCopy::default();

						let Second = WorkingCopy::default();

						Run(async {
							First.SetDirty("file:///only-first.rs", true).await;

							assert_eq!(First.GetDirtyCount(), 1);

							assert_eq!(Second.GetDirtyCount(), 0);

							assert!(!Second.IsDirty("file:///only-first.rs"));
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorDocuments"))]
	{
		Unsupported("State::WorkingCopy", "WorkingCopy", "ReactorDocuments")
	}
}
