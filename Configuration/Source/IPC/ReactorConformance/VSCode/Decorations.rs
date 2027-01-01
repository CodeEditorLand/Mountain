//! # LibraryMountain::IPC::ReactorConformance::VSCode::Decorations: VS Code decoration-cache and type-key oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Decorations`.
//! - With `ReactorDecorations`, exercises the real `DecorationsState` per-URI
//!   decoration cache and known type-key registry against expectations taken
//!   from `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/
//!   decorations/test/browser/decorationsService.test.ts`,
//!   `workbench/api/common/extHostDecorations.ts`,
//!   `workbench/api/browser/mainThreadDecorations.ts`,
//!   `workbench/api/browser/mainThreadEditors.ts` and
//!   `workbench/api/common/extHostTextEditor.ts` (cited per check).
//! - Without `ReactorDecorations`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - Mountain stores one arbitrary JSON value per URI and does not run VS
//!   Code's `FileDecoration.validate` (badge length, theme-color id or codicon
//!   rules). Provider weighting/merging, bubbling computation, cancellation and
//!   change events are outside this state.
//! - The type-key registry is membership and idempotent registration only:
//!   Mountain has no remove-type-key operation, so the
//!   `$removeTextEditorDecorationType` half of `mainThreadEditors.ts:358-368`
//!   is not asserted. Mountain's byte caps on keys are Mountain validation, not
//!   VS Code expectations, and are not asserted.
//! - Each check uses a fresh `DecorationsState::default()` and its own URIs or
//!   type keys.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Decorations` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::Decorations";

	#[cfg(feature = "ReactorDecorations")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState as DecorationsState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Entries = "VSCode::Decorations::Entries";

		let TypeKeys = "VSCode::Decorations::TypeKeys";

		let mut Checks:Vec<Check> = Vec::new();

		// Oracle: decorationsService.test.ts:64-73 and :176-201
		// (`getDecoration` returns undefined for a URI with no cached
		// decoration, including after the provider's decorations are cleared).
		// A fresh decoration state has no entries and answers `None` for an
		// unknown URI.
		Checks.push(Verify(
			"empty-state-has-no-decorations",

			Entries,

			Family,

			|| {
				let State = DecorationsState::default();

				assert!(State.GetAll().is_empty());

				assert_eq!(State.GetDecoration("file:///work/a.rs"), None);

				assert_eq!(
					State.GetDecoration("file:///work/missing.rs"),

					None
				);
			},
		));

		// Oracle: decorationsService.test.ts:79-96 (`Sync provider, sync
		// result`: the computed decoration `{ color: 'someBlue', tooltip: 'Z'
		// }` is returned for the URI and the provider is called once) and
		// extHostDecorations.ts:95-108 (a provider result is forwarded for the
		// requested URI). Setting a decoration makes it readable for that URI
		// only.
		Checks.push(Verify(
			"set-and-read-decoration-for-uri",

			Entries,

			Family,

			|| {
				let State = DecorationsState::default();

				let Decoration = json!({ "color":"someBlue", "tooltip":"Z" });

				Run(async {
					State
						.SetDecoration("file:///work/a.rs", Decoration.clone())
						.await;

					assert_eq!(
						State.GetDecoration("file:///work/a.rs"),

						Some(Decoration)
					);

					assert_eq!(State.GetAll().len(), 1);

					assert_eq!(State.GetDecoration("file:///work/b.rs"), None);
				});
			},
		));

		// Oracle: extHostDecorations.ts:95-108 (a `FileDecoration` is validated
		// and forwarded with `propagate`, `tooltip`, `badge` and `color`) and
		// mainThreadDecorations.ts:99-106 (the main thread reads the tuple back
		// as bubble/tooltip/letter/themeColor). All four fields round-trip
		// through the cache unchanged.
		Checks.push(Verify(
			"file-decoration-fields-round-trip",

			"VSCode::Decorations::FileDecoration",

			Family,

			|| {
				let State = DecorationsState::default();

				let Modified = json!({
					"badge":"M",
					"color":"gitDecoration.modifiedResourceForeground",
					"propagate":true,
					"tooltip":"Modified"
				});

				let Conflict = json!({
					"badge":"!",
					"color":"gitDecoration.conflictingResourceForeground",
					"propagate":false,
					"tooltip":"Conflict"
				});

				Run(async {
					State
						.SetDecoration(
							"file:///work/modified.rs",

							Modified.clone(),
						)
						.await;

					State
						.SetDecoration(
							"file:///work/conflict.rs",

							Conflict.clone(),
						)
						.await;

					assert_eq!(
						State.GetDecoration("file:///work/modified.rs"),

						Some(Modified)
					);

					assert_eq!(
						State.GetDecoration("file:///work/conflict.rs"),

						Some(Conflict)
					);

					let Stored = State
						.GetDecoration("file:///work/modified.rs")
						.expect("modified decoration");

					assert_eq!(Stored["badge"], json!("M"));

					assert_eq!(Stored["tooltip"], json!("Modified"));

					assert_eq!(
						Stored["color"],

						json!("gitDecoration.modifiedResourceForeground")
					);

					assert_eq!(Stored["propagate"], json!(true));
				});
			},
		));

		// Oracle: decorationsService.test.ts:41-74 (an async provider result
		// updates the decoration returned for the same URI; the service then
		// serves the computed tooltip without calling the provider again).
		// Replacing the cached value for one URI keeps one entry and returns
		// the latest value.
		Checks.push(Verify(
			"overwrite-replaces-cached-decoration",

			Entries,

			Family,

			|| {
				let State = DecorationsState::default();

				Run(async {
					State
						.SetDecoration(
							"file:///work/a.rs",

							json!({ "badge":"M", "tooltip":"Modified" }),
						)
						.await;

					State
						.SetDecoration(
							"file:///work/a.rs",

							json!({ "badge":"U", "tooltip":"Untracked" }),
						)
						.await;

					assert_eq!(State.GetAll().len(), 1);

					assert_eq!(
						State.GetDecoration("file:///work/a.rs"),

						Some(json!({ "badge":"U", "tooltip":"Untracked" }))
					);
				});
			},
		));

		// Oracle: decorationsService.test.ts:176-201 (clearing a provider's
		// decorations makes `getDecoration` return undefined) and :101-137
		// (different URIs hold independent decorations). Clearing one URI
		// drops only that URI; clearing an absent URI is a no-op.
		Checks.push(Verify(
			"clear-removes-only-target-uri",

			Entries,

			Family,

			|| {
				let State = DecorationsState::default();

				Run(async {
					State
						.SetDecoration(
							"file:///work/a.rs",

							json!({ "badge":"A" }),
						)
						.await;

					State
						.SetDecoration(
							"file:///work/b.rs",

							json!({ "badge":"B" }),
						)
						.await;

					State.ClearDecoration("file:///work/a.rs").await;

					assert_eq!(State.GetDecoration("file:///work/a.rs"), None);

					assert_eq!(
						State.GetDecoration("file:///work/b.rs"),

						Some(json!({ "badge":"B" }))
					);

					assert_eq!(State.GetAll().len(), 1);

					State.ClearDecoration("file:///work/missing.rs").await;

					assert_eq!(State.GetAll().len(), 1);

					assert_eq!(
						State.GetDecoration("file:///work/b.rs"),

						Some(json!({ "badge":"B" }))
					);
				});
			},
		));

		// Oracle: decorationsService.test.ts:101-137 (text, icon and child
		// URIs each resolve their own decoration) and extHostDecorations.ts:
		// 85-117 (the reply map is keyed per requested decoration id). The
		// snapshot contains every stored URI, and mutating the returned map
		// does not change the state.
		Checks.push(Verify(
			"get-all-returns-every-uri",

			Entries,

			Family,

			|| {
				let State = DecorationsState::default();

				Run(async {
					State
						.SetDecoration(
							"file:///work/text.txt",

							json!({ "badge":"M" }),
						)
						.await;

					State
						.SetDecoration(
							"file:///work/folder/",

							json!({ "badge":"2" }),
						)
						.await;

					State
						.SetDecoration(
							"file:///work/folder/child.txt",

							json!({ "badge":"M", "propagate":true }),
						)
						.await;

					let All = State.GetAll();

					assert_eq!(All.len(), 3);

					assert_eq!(
						All.get("file:///work/text.txt"),

						Some(&json!({ "badge":"M" }))
					);

					assert_eq!(
						All.get("file:///work/folder/"),

						Some(&json!({ "badge":"2" }))
					);

					assert_eq!(
						All.get("file:///work/folder/child.txt"),

						Some(&json!({ "badge":"M", "propagate":true }))
					);

					let mut Detached = State.GetAll();

					Detached.insert(
						"file:///work/mutated.txt".to_string(),

						json!({ "badge":"X" }),
					);

					assert_eq!(State.GetAll().len(), 3);

					assert_eq!(
						State.GetDecoration("file:///work/mutated.txt"),

						None
					);
				});
			},
		));

		// Oracle: mainThreadEditors.ts:358-361
		// (`$registerTextEditorDecorationType` records the key in
		// `_registeredDecorationTypes` and registers it with the editor
		// service) and extHostTextEditor.ts:20-35 (each decoration type key is
		// registered once when created). A new key is unknown, the first
		// registration reports it new, a repeated registration reports it
		// already known, and a distinct key registers independently.
		Checks.push(Verify(
			"type-key-registration-reports-new-and-known",

			TypeKeys,

			Family,

			|| {
				let State = DecorationsState::default();

				assert!(!State.IsTypeKeyKnown("gitDecoration"));

				Run(async {
					assert!(State.RegisterTypeKey("gitDecoration").await);

					assert!(State.IsTypeKeyKnown("gitDecoration"));

					assert!(!State.RegisterTypeKey("gitDecoration").await);

					assert!(State.IsTypeKeyKnown("gitDecoration"));

					assert!(State.RegisterTypeKey("errorDecoration").await);

					assert!(State.IsTypeKeyKnown("errorDecoration"));

					assert!(!State.IsTypeKeyKnown("missingDecoration"));
				});
			},
		));

		// Oracle: mainThreadEditors.ts:358-368 (registered decoration type keys
		// are tracked separately from the decorations applied to editor
		// ranges) and decorationsService.test.ts:176-201 (clearing a
		// provider's decoration data removes the per-resource decoration).
		// Clearing every decoration entry leaves the known type-key registry
		// intact.
		Checks.push(Verify(
			"type-keys-survive-decoration-clear",

			TypeKeys,

			Family,

			|| {
				let State = DecorationsState::default();

				Run(async {
					assert!(State.RegisterTypeKey("gitDecoration").await);

					State
						.SetDecoration(
							"file:///work/a.rs",

							json!({ "badge":"M" }),
						)
						.await;

					State.ClearDecoration("file:///work/a.rs").await;

					assert!(State.GetAll().is_empty());

					assert!(State.IsTypeKeyKnown("gitDecoration"));

					assert!(State.RegisterTypeKey("customDecoration").await);

					assert!(State.GetAll().is_empty());

					assert!(State.IsTypeKeyKnown("customDecoration"));
				});
			},
		));

		Suite::new("VSCode::Decorations", Family, Checks)
	}

	#[cfg(not(feature = "ReactorDecorations"))]
	{
		Suite::new(
			"VSCode::Decorations",

			Family,

			vec![Check::Unsupported(
				"VSCode::Decorations/feature-off",

				"VSCode::Decorations::Entries",

				Family,

				"ReactorDecorations not compiled: no decoration-state reactor is available to exercise",
			)],
		)
	}
}
