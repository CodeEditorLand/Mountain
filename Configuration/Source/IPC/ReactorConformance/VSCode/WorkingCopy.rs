//! # LibraryMountain::IPC::ReactorConformance::VSCode::WorkingCopy: VS Code working-copy dirty-state oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::WorkingCopy`.
//! - With `ReactorDocuments`, exercises the real `WorkingCopy` dirty-set handle
//!   against expectations copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/
//!   workingCopy/test/common/workingCopyService.test.ts` and the dirty-tracking
//!   getters in
//!   `vs/workbench/services/workingCopy/common/workingCopyService.ts` (cited
//!   per check).
//! - Without `ReactorDocuments`, the suite holds one `Unsupported` check naming
//!   the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `WorkingCopyService` tracks registered `IWorkingCopy` objects
//!   per resource and type id and removes a working copy when its registration
//!   disposable runs. Mountain's `WorkingCopy` state tracks a URI dirty set, so
//!   `modifiedCount`, per-type-id dirty queries, unregister-on-dispose and
//!   change events are outside this suite.
//! - Each check uses a fresh `WorkingCopy::default()` and its own resource
//!   URIs, so no dirty state leaks between checks.

/// Builds the `VSCode::WorkingCopy` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::WorkingCopy";

	#[cfg(feature = "ReactorDocuments")]
	{
		use crate::{
			ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy as WorkingCopy,
			IPC::ReactorConformance::Runtime::Run,
		};
		use super::Check::Fn as Verify;

		let Dirty = "VSCode::WorkingCopy::Dirty";

		let Resource_A = "file:///some/folder/file.txt";

		let Resource_B = "file:///some/folder/file-dirty.txt";

		let Resource_C = "file:///some/folder/file-third.txt";

		let mut Checks: Vec<Check> = Vec::new();

		// Oracle: workingCopyService.test.ts:35-38, 53-59 (a fresh registry and
		// a clean working copy report hasDirty false, dirtyCount 0 and isDirty
		// false) and workingCopyService.ts:320-340 (hasDirty/dirtyCount derive
		// from the dirty working copies).
		Checks.push(Verify(
			"clean-registry-reports-no-dirty",
			Dirty,
			Family,
			|| {
				let State = WorkingCopy::default();

				assert_eq!(State.GetDirtyCount(), 0);

				assert!(!State.IsDirty(Resource_A));

				assert!(State.GetAllDirty().is_empty());

				Run(async {
					// Marking a clean resource clean keeps it out of the dirty
					// set.
					State.SetDirty(Resource_A, false).await;

					assert_eq!(State.GetDirtyCount(), 0);

					assert!(!State.IsDirty(Resource_A));

					assert!(State.GetAllDirty().is_empty());
				});
			},
		));

		// Oracle: workingCopyService.test.ts:65-78 (setDirty(true) makes the
		// working copy dirty: dirtyCount 1, dirtyWorkingCopies length 1,
		// isDirty true, hasDirty true).
		Checks.push(Verify(
			"marking-dirty-updates-count-and-listing",
			Dirty,
			Family,
			|| {
				let State = WorkingCopy::default();

				Run(async {
					State.SetDirty(Resource_A, true).await;

					assert!(State.IsDirty(Resource_A));

					assert_eq!(State.GetDirtyCount(), 1);

					assert_eq!(
						State.GetAllDirty(),
						vec![Resource_A.to_string()]
					);
				});
			},
		));

		// Oracle: workingCopyService.test.ts:89-95 (setDirty(false) on a dirty
		// working copy clears dirtyCount, isDirty and hasDirty).
		Checks.push(Verify(
			"marking-clean-removes-from-dirty",
			Dirty,
			Family,
			|| {
				let State = WorkingCopy::default();

				Run(async {
					State.SetDirty(Resource_A, true).await;

					assert_eq!(State.GetDirtyCount(), 1);

					State.SetDirty(Resource_A, false).await;

					assert_eq!(State.GetDirtyCount(), 0);

					assert!(!State.IsDirty(Resource_A));

					assert!(State.GetAllDirty().is_empty());
				});
			},
		));

		// Oracle: workingCopyService.test.ts:169-199 (each dirty working copy
		// adds one to dirtyCount and one entry to the dirty listing; cleaning
		// one copy decrements the count while the other dirty copies remain
		// dirty) and :104-116 (a second resource starts clean and becomes dirty
		// on its own).
		Checks.push(Verify(
			"multiple-resources-count-independently",
			Dirty,
			Family,
			|| {
				let State = WorkingCopy::default();

				Run(async {
					for Resource in [Resource_A, Resource_B, Resource_C] {
						State.SetDirty(Resource, true).await;
					}

					assert_eq!(State.GetDirtyCount(), 3);

					assert!(State.IsDirty(Resource_A));

					assert!(State.IsDirty(Resource_B));

					assert!(State.IsDirty(Resource_C));

					let mut Listing = State.GetAllDirty();

					Listing.sort();

					let mut Expected = vec![
						Resource_A.to_string(),
						Resource_B.to_string(),
						Resource_C.to_string(),
					];

					Expected.sort();

					assert_eq!(Listing, Expected);

					State.SetDirty(Resource_B, false).await;

					assert_eq!(State.GetDirtyCount(), 2);

					assert!(!State.IsDirty(Resource_B));

					assert!(State.IsDirty(Resource_A));

					assert!(State.IsDirty(Resource_C));

					let Listing = State.GetAllDirty();

					assert_eq!(Listing.len(), 2);

					assert!(Listing.contains(&Resource_A.to_string()));

					assert!(Listing.contains(&Resource_C.to_string()));

					assert!(!Listing.contains(&Resource_B.to_string()));
				});
			},
		));

		// Oracle: workingCopyService.ts:330-340 (dirtyCount counts each dirty
		// working copy once) with workingCopyService.test.ts:65-78 (setting the
		// same copy dirty twice leaves dirtyCount at 1).
		Checks.push(Verify(
			"repeated-marking-is-idempotent",
			Dirty,
			Family,
			|| {
				let State = WorkingCopy::default();

				Run(async {
					State.SetDirty(Resource_A, true).await;

					State.SetDirty(Resource_A, true).await;

					assert_eq!(State.GetDirtyCount(), 1);

					assert_eq!(
						State.GetAllDirty(),
						vec![Resource_A.to_string()]
					);

					State.SetDirty(Resource_A, false).await;

					State.SetDirty(Resource_A, false).await;

					assert_eq!(State.GetDirtyCount(), 0);

					assert!(State.GetAllDirty().is_empty());
				});
			},
		));

		// Oracle: workingCopyService.test.ts:35-38, 65-78, 104-116 (isDirty is
		// evaluated per resource: a dirty resource is true while an untouched
		// resource stays false and is absent from the dirty listing).
		Checks.push(Verify(
			"dirty-state-is-per-resource",
			Dirty,
			Family,
			|| {
				let State = WorkingCopy::default();

				Run(async {
					State.SetDirty(Resource_A, true).await;

					assert!(State.IsDirty(Resource_A));

					assert!(!State.IsDirty(Resource_B));

					assert_eq!(State.GetDirtyCount(), 1);

					assert_eq!(
						State.GetAllDirty(),
						vec![Resource_A.to_string()]
					);
				});
			},
		));

		// Oracle: workingCopyService.test.ts:35-38, 89-95 (isDirty is false for
		// a resource that was never made dirty, and clearing dirty state for an
		// unknown resource does not change the dirty count or the dirty
		// listing).
		Checks.push(Verify(
			"cleaning-unknown-resource-is-noop",
			Dirty,
			Family,
			|| {
				let State = WorkingCopy::default();

				Run(async {
					State.SetDirty(Resource_A, true).await;

					State
						.SetDirty("file:///some/folder/never-opened.txt", false)
						.await;

					assert_eq!(State.GetDirtyCount(), 1);

					assert!(State.IsDirty(Resource_A));

					assert!(
						!State.IsDirty("file:///some/folder/never-opened.txt")
					);

					assert_eq!(
						State.GetAllDirty(),
						vec![Resource_A.to_string()]
					);
				});
			},
		));

		Suite::new("VSCode::WorkingCopy", Family, Checks)
	}

	#[cfg(not(feature = "ReactorDocuments"))]
	{
		Suite::new(
			"VSCode::WorkingCopy",
			Family,
			vec![Check::Unsupported(
				"VSCode::WorkingCopy::Dirty/feature-off",
				"VSCode::WorkingCopy::Dirty",
				Family,
				"ReactorDocuments not compiled: no working-copy dirty-state reactor is available to exercise",
			)],
		)
	}
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
