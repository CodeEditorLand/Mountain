//! # LibraryMountain::IPC::ReactorConformance::State::Decorations: decorations reactor checks
//!
//! ## Contract
//!
//! - With `ReactorDecorations`, exercises decoration entry set/replace/clear,
//!   detached reads and type-key registration through the real
//!   `DecorationsState` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Decorations` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorDecorations")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState as DecorationsState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Decorations";

		let SetDecoration = "Decorations::SetDecoration";

		let ClearDecoration = "Decorations::ClearDecoration";

		let RegisterTypeKey = "Decorations::RegisterTypeKey";

		let IsTypeKeyKnown = "Decorations::IsTypeKeyKnown";

		let GetAll = "Decorations::GetAll";

		Suite::new(
			"State::Decorations",

			Family,

			vec![
				Verify("set-and-replace-entry", SetDecoration, Family, || {
					let State = DecorationsState::default();

					assert!(State.GetAll().is_empty());

					Run(async {
						State
							.SetDecoration(
								"file:///build.rs",

								json!({ "badge": "1" }),
							)
							.await;

						assert_eq!(State.GetAll().len(), 1);

						assert_eq!(
							State.GetDecoration("file:///build.rs"),

							Some(json!({ "badge": "1" }))
						);

						State
							.SetDecoration(
								"file:///build.rs",

								json!({ "badge": "2" }),
							)
							.await;

						assert_eq!(State.GetAll().len(), 1);

						assert_eq!(
							State.GetDecoration("file:///build.rs"),

							Some(json!({ "badge": "2" }))
						);
					});
				}),

				Verify(
					"clear-drops-only-target",

					ClearDecoration,

					Family,

					|| {
						let State = DecorationsState::default();

						Run(async {
							State
								.SetDecoration(
									"file:///a.rs",

									json!({ "badge": "A" }),
								)
								.await;

							State
								.SetDecoration(
									"file:///b.rs",

									json!({ "badge": "B" }),
								)
								.await;

							State.ClearDecoration("file:///a.rs").await;

							assert_eq!(State.GetAll().len(), 1);

							assert_eq!(
								State.GetDecoration("file:///a.rs"),

								None
							);

							assert_eq!(
								State.GetDecoration("file:///b.rs"),

								Some(json!({ "badge": "B" }))
							);

							State.ClearDecoration("file:///missing.rs").await;

							assert_eq!(State.GetAll().len(), 1);
						});
					},
				),

				Verify(
					"first-registration-is-new-then-known",

					RegisterTypeKey,

					Family,

					|| {
						let State = DecorationsState::default();

						assert!(!State.IsTypeKeyKnown("gitDecoration"));

						Run(async {
							assert!(
								State.RegisterTypeKey("gitDecoration").await
							);

							assert!(State.IsTypeKeyKnown("gitDecoration"));

							assert!(
								!State.RegisterTypeKey("gitDecoration").await
							);

							assert!(
								State.RegisterTypeKey("errorDecoration").await
							);

							assert!(State.IsTypeKeyKnown("errorDecoration"));
						});
					},
				),

				Verify(
					"type-keys-are-independent-from-entries",

					IsTypeKeyKnown,

					Family,

					|| {
						let State = DecorationsState::default();

						Run(async {
							assert!(
								State.RegisterTypeKey("gitDecoration").await
							);

							State
								.SetDecoration(
									"file:///a.rs",

									json!({ "badge": "M" }),
								)
								.await;

							State.ClearDecoration("file:///a.rs").await;

							assert!(State.GetAll().is_empty());

							assert!(State.IsTypeKeyKnown("gitDecoration"));

							assert!(
								State.RegisterTypeKey("customDecoration").await
							);

							assert!(State.GetAll().is_empty());

							assert!(!State.IsTypeKeyKnown("missingDecoration"));
						});
					},
				),

				Verify(
					"reads-hand-out-detached-values",

					GetAll,

					Family,

					|| {
						let State = DecorationsState::default();

						Run(async {
							State
								.SetDecoration(
									"file:///a.rs",

									json!({ "badge": "M" }),
								)
								.await;

							let mut Detached = State.GetAll();

							Detached.insert(
								"file:///mutated.rs".to_string(),

								json!({ "badge": "X" }),
							);

							assert_eq!(State.GetAll().len(), 1);

							assert!(
								State
									.GetDecoration("file:///mutated.rs")
									.is_none()
							);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorDecorations"))]
	{
		Unsupported("State::Decorations", "Decorations", "ReactorDecorations")
	}
}
