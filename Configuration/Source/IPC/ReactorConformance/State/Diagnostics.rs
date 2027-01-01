//! # LibraryMountain::IPC::ReactorConformance::State::Diagnostics: diagnostics reactor checks
//!
//! ## Contract
//!
//! - With `ReactorDiagnostics`, exercises owner/resource-scoped diagnostic set
//!   and clear operations through the real `DiagnosticsState` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Diagnostics` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorDiagnostics")]
	{

		use crate::{
			ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics as DiagnosticsState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Diagnostics";

		let SetByOwner = "Diagnostics::SetByOwner";

		let SetByOwnerAndResource = "Diagnostics::SetByOwnerAndResource";

		let ClearByOwnerAndResource = "Diagnostics::ClearByOwnerAndResource";

		let ClearByOwner = "Diagnostics::ClearByOwner";

		let ClearAll = "Diagnostics::ClearAll";

		let Marker = |Message:&str| {
			MarkerDataDTO {
				Severity:8,

				Message:Message.to_string(),

				..Default::default()
			}
		};

		Suite::new(
			"State::Diagnostics",

			Family,

			vec![
				Verify(
					"replace-owner-drops-absent-resources",

					SetByOwner,

					Family,

					|| {
						let State = DiagnosticsState::default();

						Run(async {
							let OwnerA = BBTreeMap::from([
								(
									"file:///shared.rs".to_string(),

									vec![Marker("a-shared")],
								),

								(
									"file:///a.rs".to_string(),

									vec![Marker("a-only")],
								),
							]);

							let OwnerB = BBTreeMap::from([(
								"file:///shared.rs".to_string(),

								vec![Marker("b-shared")],
							)]);

							State
								.SetByOwner("owner-a".to_string(), OwnerA)
								.await;

							State
								.SetByOwner("owner-b".to_string(), OwnerB)
								.await;

							assert_eq!(State.GetByOwner("owner-a").len(), 2);

							assert_eq!(State.GetByOwner("owner-b").len(), 1);

							assert_eq!(
								State.GetByOwnerAndResource(
									"owner-b",

									"file:///shared.rs"
								)[0]
								.Message,

								"b-shared"
							);

							State
								.SetByOwner(
									"owner-a".to_string(),

									BBTreeMap::from([(
										"file:///fresh.rs".to_string(),

										vec![Marker("fresh")],
									)]),
								)
								.await;

							assert!(
								State
									.GetByOwnerAndResource(
										"owner-a",

										"file:///a.rs"
									)
									.is_empty()
							);

							assert_eq!(
								State.GetByOwnerAndResource(
									"owner-a",

									"file:///fresh.rs"
								)[0]
								.Message,

								"fresh"
							);

							// Inserting an empty owner map keeps the owner key.
							State
								.SetByOwner("empty".to_string(), BBTreeMap::new())
								.await;

							assert!(State.GetByOwner("empty").is_empty());

							assert!(State.GetAll().contains_key("empty"));
						});
					},
				),

				Verify(
					"add-and-replace-single-resource",

					SetByOwnerAndResource,

					Family,

					|| {
						let State = DiagnosticsState::default();

						Run(async {
							State
								.SetByOwnerAndResource(
									"rustc".to_string(),

									"file:///a.rs".to_string(),

									vec![Marker("a")],
								)
								.await;

							State
								.SetByOwnerAndResource(
									"rustc".to_string(),

									"file:///b.rs".to_string(),

									vec![Marker("b1"), Marker("b2")],
								)
								.await;

							assert_eq!(State.GetByOwner("rustc").len(), 2);

							assert_eq!(
								State
									.GetByOwnerAndResource(
										"rustc",

										"file:///b.rs"
									)
									.len(),

								2
							);

							assert_eq!(
								State.GetByOwnerAndResource(
									"rustc",

									"file:///a.rs"
								)[0]
								.Message,

								"a"
							);

							State
								.SetByOwnerAndResource(
									"rustc".to_string(),

									"file:///a.rs".to_string(),

									vec![Marker("a2")],
								)
								.await;

							assert_eq!(
								State.GetByOwnerAndResource(
									"rustc",

									"file:///a.rs"
								)[0]
								.Message,

								"a2"
							);

							assert_eq!(State.GetByOwner("rustc").len(), 2);
						});
					},
				),

				Verify(
					"clear-is-scoped-to-owner-and-resource",

					ClearByOwnerAndResource,

					Family,

					|| {
						let State = DiagnosticsState::default();

						Run(async {
							State
								.SetByOwner(
									"owner-a".to_string(),

									BBTreeMap::from([
										(
											"file:///shared.rs".to_string(),

											vec![Marker("a-shared")],
										),

										(
											"file:///a.rs".to_string(),

											vec![Marker("a-only")],
										),
									]),
								)
								.await;

							State
								.SetByOwner(
									"owner-b".to_string(),

									BBTreeMap::from([(
										"file:///shared.rs".to_string(),

										vec![Marker("b-shared")],
									)]),
								)
								.await;

							State
								.ClearByOwnerAndResource(
									"owner-b",

									"file:///shared.rs",
								)
								.await;

							assert!(State.GetByOwner("owner-b").is_empty());

							assert_eq!(State.GetByOwner("owner-a").len(), 2);

							State
								.ClearByOwnerAndResource(
									"owner-a",

									"file:///shared.rs",
								)
								.await;

							assert_eq!(
								State.GetByOwnerAndResource(
									"owner-a",

									"file:///a.rs"
								)[0]
								.Message,

								"a-only"
							);

							assert!(
								State
									.GetByOwnerAndResource(
										"missing",

										"file:///none"
									)
									.is_empty()
							);

							assert!(
								State
									.GetByOwnerAndResource(
										"owner-a",

										"file:///none"
									)
									.is_empty()
							);
						});
					},
				),

				Verify(
					"clear-owner-drops-owner-map",

					ClearByOwner,

					Family,

					|| {
						let State = DiagnosticsState::default();

						Run(async {
							State
								.SetByOwnerAndResource(
									"rustc".to_string(),

									"file:///a.rs".to_string(),

									vec![Marker("a")],
								)
								.await;

							State.ClearByOwner("rustc").await;

							assert!(State.GetByOwner("rustc").is_empty());

							assert!(State.GetAll().is_empty());

							State.ClearByOwner("missing").await;

							assert!(State.GetAll().is_empty());
						});
					},
				),

				Verify("clear-all-drops-every-owner", ClearAll, Family, || {
					let State = DiagnosticsState::default();

					Run(async {
						State
							.SetByOwnerAndResource(
								"one".to_string(),

								"file:///x".to_string(),

								vec![Marker("x")],
							)
							.await;

						State
							.SetByOwnerAndResource(
								"two".to_string(),

								"file:///y".to_string(),

								vec![Marker("y")],
							)
							.await;

						assert_eq!(State.GetAll().len(), 2);

						State.ClearAll().await;

						assert!(State.GetAll().is_empty());
					});
				}),
			],
		)
	}

	#[cfg(not(feature = "ReactorDiagnostics"))]
	{
		Unsupported("State::Diagnostics", "Diagnostics", "ReactorDiagnostics")
	}
}

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use bbtree::unsync::BBTreeMap;
