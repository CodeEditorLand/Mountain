//! # LibraryMountain::IPC::ReactorConformance::VSCode::Diagnostics: VS Code marker-service oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Diagnostics`.
//! - With `ReactorDiagnostics`, exercises the real `DiagnosticsState` handle
//!   against expectations copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/platform/markers/test/
//!   common/markerService.test.ts` and the `MarkerSeverity` wire values in
//!   `vs/platform/markers/common/markers.ts` (cited per check).
//!   `SetByOwner`/`ClearByOwner` model `changeAll(owner, data)` and
//!   `SetByOwnerAndResource`/`ClearByOwnerAndResource` model `changeOne(owner,
//!   resource, markers)`.
//! - Without `ReactorDiagnostics`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `MarkerService` filters reads by owner, resource and severity
//!   and can hide markers behind resource filters. Mountain exposes per-owner,
//!   per-resource and whole-map reads only, so severity-filtered reads, `take`,
//!   `remove` and `installResourceFilter` live outside this suite.
//! - `changeOne` with an empty list prunes empty owner indexes in VS Code;
//!   Mountain removes the resource from the owner map and may retain an empty
//!   owner entry. The checks assert observable marker counts, not retained
//!   empty index sizes.
//! - Each check uses a fresh `DiagnosticsState::default()`; no state leaks
//!   between checks.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Diagnostics` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::Diagnostics";

	#[cfg(feature = "ReactorDiagnostics")]
	{

		use Common::Contract::Diagnostic::DTO::{
			MarkerData::DTOMarkerData as MarkerDataDTO,
			MarkerSeverity::DTOMarkerSeverity as MarkerSeverity,
		};

		use crate::{
			ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics as DiagnosticsState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Markers = "VSCode::Diagnostics::Markers";

		let Marker = |Severity:u32, Message:&str| {
			MarkerDataDTO {
				Severity,

				Message:Message.to_string(),

				StartLineNumber:1,

				StartColumn:1,

				EndLineNumber:1,

				EndColumn:1,

				..Default::default()
			}
		};

		let Owner_Count =
			|Resources:&BBTreeMap<String, Vec<MarkerDataDTO>>| -> usize {
				Resources.values().map(|Markers| Markers.len()).sum()
			};

		let Total_Count = |Owners:&BBTreeMap<
			String,

			BBTreeMap<String, Vec<MarkerDataDTO>>,

		>|
		 -> usize {
			Owners.values().map(Owner_Count).sum()
		};

		let Shared = "file:///path/shared.cs";

		let mut Checks:Vec<Check> = Vec::new();

		// Oracle: markerService.test.ts:33-62 (`query`: changeAll per owner and
		// reads scoped to owner, resource or owner+resource) and
		// markers.ts:62-67 (Error = 8, Warning = 4).
		Checks.push(Verify(
			"query-by-owner-and-resource",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Resource = "file:///c/test/file.cs";

					State
						.SetByOwner(
							"far".to_string(),

							BBTreeMap::from([(
								Resource.to_string(),

								vec![Marker(8, "far-error")],
							)]),
						)
						.await;

					assert_eq!(Total_Count(&State.GetAll()), 1);

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 1);

					assert_eq!(
						State.GetByOwnerAndResource("far", Resource).len(),

						1
					);

					State
						.SetByOwner(
							"boo".to_string(),

							BBTreeMap::from([(
								Resource.to_string(),

								vec![Marker(4, "boo-warning")],
							)]),
						)
						.await;

					assert_eq!(Total_Count(&State.GetAll()), 2);

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 1);

					assert_eq!(Owner_Count(&State.GetByOwner("boo")), 1);

					assert_eq!(
						State.GetByOwnerAndResource("far", Resource)[0]
							.Severity,

						8,

						"MarkerSeverity.Error is 8 (markers.ts:62-67)"
					);

					assert_eq!(
						State.GetByOwnerAndResource("boo", Resource)[0]
							.Severity,

						4,

						"MarkerSeverity.Warning is 4 (markers.ts:62-67)"
					);

					assert!(State.GetByOwner("missing").is_empty());

					assert!(
						State
							.GetByOwnerAndResource("far", "file:///missing.cs")
							.is_empty()
					);
				});
			},
		));

		// Oracle: markerService.test.ts:65-81 (`changeOne override`: changeOne
		// replaces the markers for one owner+resource and leaves another owner
		// on the same resource untouched; a second changeOne replaces the
		// list).
		Checks.push(Verify(
			"change-one-replaces-owner-resource",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Resource = "file:///path/only.cs";

					State
						.SetByOwnerAndResource(
							"far".to_string(),

							Resource.to_string(),

							vec![Marker(8, "far-one")],
						)
						.await;

					assert_eq!(Total_Count(&State.GetAll()), 1);

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 1);

					State
						.SetByOwnerAndResource(
							"boo".to_string(),

							Resource.to_string(),

							vec![Marker(8, "boo-one")],
						)
						.await;

					assert_eq!(Total_Count(&State.GetAll()), 2);

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 1);

					assert_eq!(Owner_Count(&State.GetByOwner("boo")), 1);

					State
						.SetByOwnerAndResource(
							"far".to_string(),

							Resource.to_string(),

							vec![Marker(8, "far-two"), Marker(8, "far-three")],
						)
						.await;

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 2);

					assert_eq!(Owner_Count(&State.GetByOwner("boo")), 1);

					assert_eq!(Total_Count(&State.GetAll()), 3);

					assert_eq!(
						State.GetByOwnerAndResource("far", Resource).len(),

						2
					);
				});
			},
		));

		// Oracle: markerService.test.ts:83-101 (`changeOne/All clears`:
		// changeOne with an empty marker list clears only that owner+resource;
		// another owner's markers on the same resource remain readable).
		Checks.push(Verify(
			"change-one-empty-clears-only-owner-resource",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Resource = "file:///path/only.cs";

					State
						.SetByOwnerAndResource(
							"far".to_string(),

							Resource.to_string(),

							vec![Marker(8, "far")],
						)
						.await;

					State
						.SetByOwnerAndResource(
							"boo".to_string(),

							Resource.to_string(),

							vec![Marker(8, "boo")],
						)
						.await;

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 1);

					assert_eq!(Owner_Count(&State.GetByOwner("boo")), 1);

					assert_eq!(Total_Count(&State.GetAll()), 2);

					State.ClearByOwnerAndResource("far", Resource).await;

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 0);

					assert!(
						State.GetByOwnerAndResource("far", Resource).is_empty()
					);

					assert_eq!(Owner_Count(&State.GetByOwner("boo")), 1);

					assert_eq!(Total_Count(&State.GetAll()), 1);
				});
			},
		));

		// Oracle: markerService.test.ts:83-101 (`changeOne/All clears`:
		// changeAll with an empty list clears the whole owner, leaving another
		// owner's markers readable; clearing the last owner empties the read).
		Checks.push(Verify(
			"change-all-empty-clears-only-owner",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Resource = "file:///path/only.cs";

					State
						.SetByOwnerAndResource(
							"far".to_string(),

							Resource.to_string(),

							vec![Marker(8, "far")],
						)
						.await;

					State
						.SetByOwnerAndResource(
							"boo".to_string(),

							Resource.to_string(),

							vec![Marker(8, "boo")],
						)
						.await;

					assert_eq!(Total_Count(&State.GetAll()), 2);

					State.ClearByOwner("far").await;

					assert!(State.GetByOwner("far").is_empty());

					assert_eq!(Owner_Count(&State.GetByOwner("boo")), 1);

					assert_eq!(Total_Count(&State.GetAll()), 1);

					State.ClearByOwner("boo").await;

					assert!(State.GetByOwner("boo").is_empty());

					assert_eq!(Total_Count(&State.GetAll()), 0);
				});
			},
		));

		// Oracle: markerService.test.ts:103-148 (clearing one resource or owner
		// prunes only that index and preserves the remaining owner/resource
		// associations).
		Checks.push(Verify(
			"clearing-prunes-only-target-associations",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Other = "file:///path/other.cs";

					State
						.SetByOwnerAndResource(
							"first".to_string(),

							Shared.to_string(),

							vec![Marker(8, "first-shared")],
						)
						.await;

					State
						.SetByOwnerAndResource(
							"first".to_string(),

							Other.to_string(),

							vec![Marker(8, "first-other")],
						)
						.await;

					State
						.SetByOwnerAndResource(
							"second".to_string(),

							Shared.to_string(),

							vec![Marker(8, "second-shared")],
						)
						.await;

					assert_eq!(Total_Count(&State.GetAll()), 3);

					State.ClearByOwnerAndResource("first", Other).await;

					assert_eq!(Total_Count(&State.GetAll()), 2);

					assert_eq!(Owner_Count(&State.GetByOwner("first")), 1);

					assert_eq!(Owner_Count(&State.GetByOwner("second")), 1);

					assert_eq!(
						State.GetByOwnerAndResource("first", Shared)[0].Message,

						"first-shared"
					);

					State.ClearByOwnerAndResource("first", Shared).await;

					assert_eq!(Total_Count(&State.GetAll()), 1);

					assert!(State.GetByOwner("first").is_empty());

					assert_eq!(Owner_Count(&State.GetByOwner("second")), 1);

					assert_eq!(
						State.GetByOwnerAndResource("second", Shared)[0]
							.Message,

						"second-shared"
					);

					State.ClearByOwnerAndResource("second", Shared).await;

					assert_eq!(Total_Count(&State.GetAll()), 0);

					assert!(State.GetByOwner("first").is_empty());

					assert!(State.GetByOwner("second").is_empty());
				});
			},
		));

		// Oracle: markerService.test.ts:174-186 (`changeAll merges`: two
		// markers for the same resource under one owner are both retained under
		// that one resource entry).
		Checks.push(Verify(
			"change-all-merges-markers-for-same-resource",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Resource = "file:///c/test/file.cs";

					State
						.SetByOwner(
							"far".to_string(),

							BBTreeMap::from([(
								Resource.to_string(),

								vec![Marker(8, "one"), Marker(8, "two")],
							)]),
						)
						.await;

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 2);

					assert_eq!(State.GetByOwner("far").len(), 1);

					assert_eq!(
						State.GetByOwnerAndResource("far", Resource).len(),

						2
					);

					assert_eq!(Total_Count(&State.GetAll()), 2);
				});
			},
		));

		// Oracle: markerService.test.ts:188-214 (`changeAll must not break
		// integrity, issue #12635`: replacing one owner's map keeps the other
		// owner's markers on the shared resource).
		Checks.push(Verify(
			"overlapping-owners-on-same-resource-survive",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Path1 = "scheme:path1";

					let Path2 = "scheme:path2";

					State
						.SetByOwner(
							"far".to_string(),

							BBTreeMap::from([
								(Path1.to_string(), vec![Marker(8, "far-1")]),

								(Path2.to_string(), vec![Marker(8, "far-2")]),
							]),
						)
						.await;

					State
						.SetByOwner(
							"boo".to_string(),

							BBTreeMap::from([(
								Path1.to_string(),

								vec![Marker(8, "boo-1")],
							)]),
						)
						.await;

					State
						.SetByOwner(
							"far".to_string(),

							BBTreeMap::from([
								(Path1.to_string(), vec![Marker(8, "far-1b")]),

								(Path2.to_string(), vec![Marker(8, "far-2b")]),
							]),
						)
						.await;

					assert_eq!(Owner_Count(&State.GetByOwner("far")), 2);

					assert_eq!(Owner_Count(&State.GetByOwner("boo")), 1);

					assert_eq!(
						State.GetByOwnerAndResource("far", Path1).len(),

						1
					);

					assert_eq!(
						State.GetByOwnerAndResource("boo", Path1).len(),

						1
					);

					assert_eq!(
						State.GetByOwnerAndResource("far", Path2).len(),

						1
					);

					assert_eq!(Total_Count(&State.GetAll()), 3);
				});
			},
		));

		// Oracle: markers.ts:62-67 (`MarkerSeverity`: Hint = 1, Info = 2,
		// Warning = 4, Error = 8). Each severity value survives a state
		// round-trip and resolves back to the same severity kind.
		Checks.push(Verify(
			"severity-wire-values-roundtrip",

			Markers,

			Family,

			|| {
				let State = DiagnosticsState::default();

				Run(async {
					let Resource = "file:///path/severities.cs";

					let Expected = [
						(MarkerSeverity::Hint as u32, MarkerSeverity::Hint),
						(
							MarkerSeverity::Information as u32,

							MarkerSeverity::Information,
						),
						(
							MarkerSeverity::Warning as u32,

							MarkerSeverity::Warning,
						),
						(MarkerSeverity::Error as u32, MarkerSeverity::Error),
					];

					assert_eq!(
						Expected.map(|(Severity, _)| Severity),

						[1, 2, 4, 8],

						"MarkerSeverity wire values (markers.ts:62-67)"
					);

					let Stored_Markers = Expected
						.iter()
						.map(|(Severity, _)| Marker(*Severity, "severity"))
						.collect::<Vec<_>>();

					State
						.SetByOwnerAndResource(
							"sev".to_string(),

							Resource.to_string(),

							Stored_Markers,
						)
						.await;

					let Stored = State.GetByOwnerAndResource("sev", Resource);

					assert_eq!(Stored.len(), 4);

					for (Index, (Severity, Kind)) in Expected.iter().enumerate()

					{
						assert_eq!(Stored[Index].Severity, *Severity);

						assert_eq!(Stored[Index].GetSeverity(), Some(*Kind));
					}
				});
			},
		));

		Suite::new("VSCode::Diagnostics", Family, Checks)
	}

	#[cfg(not(feature = "ReactorDiagnostics"))]
	{
		Suite::new(
			"VSCode::Diagnostics",

			Family,

			vec![Check::Unsupported(
				"VSCode::Diagnostics::Markers/feature-off",

				"VSCode::Diagnostics::Markers",

				Family,

				"ReactorDiagnostics not compiled: no diagnostics state reactor is available to exercise",
			)],
		)
	}
}

use bbtree::unsync::BBTreeMap;
