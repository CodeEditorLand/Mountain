//! # LibraryMountain::IPC::ReactorConformance::VSCode::ScannedExtensions: VS Code extension-description registry oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::ScannedExtensions`.
//! - With `ReactorExtensionState`, exercises the real `ScannedExtensions`
//!   registry against expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/
//!   extensions/common/extensionDescriptionRegistry.ts` (`_initialize`
//!   populates the identifier map, `containsExtension`,
//!   `getExtensionDescription`, `getAllExtensionDescriptions`, `set`,
//!   `deltaExtensions`, `removeExtensions`) and
//!   `workbench/services/extensions/test/common/extensionDescriptionRegistry.
//!   test.ts` (removing and adding the same extension at a different version,
//!   the `IExtensionDescription` fields used by the test's `desc` helper),
//!   cited per check.
//! - Without `ReactorExtensionState`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `ExtensionDescriptionRegistry` keeps descriptions in a sorted
//!   array (builtin, user, under-development, then folder basename) and its
//!   `_initialize` skips a duplicate identifier within one batch. Mountain's
//!   `ScannedExtensions` is an identifier-keyed map; checks assert membership,
//!   counts and metadata, not iteration order or duplicate-in-batch handling.
//!   Replacement of an identifier is exercised through remove-then-add, which
//!   mirrors `deltaExtensions([extensionA2], [idA])` in the vendored test.
//! - VS Code exposes activation-event queries and UUID lookup over the
//!   registry. Mountain's scanned-extension state exposes identifier lookup,
//!   listing, count, contains and whole-table replacement only, so activation
//!   maps and UUID lookup are outside this suite.
//! - Each check uses a fresh `ScannedExtensions::default()` and synthetic
//!   extension identifiers, so no state leaks between checks.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::ScannedExtensions` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::ScannedExtensions";

	#[cfg(feature = "ReactorExtensionState")]
	{

		use serde_json::json;

		use crate::{
			ApplicationState::{
				DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
				State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow as ScannedExtensionsState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Registry = "VSCode::ScannedExtensions::Registry";

		let mut Checks:Vec<Check> = Vec::new();

		let Description =
			|Identifier:&str, Version:&str| -> ExtensionDescriptionStateDTO {
				ExtensionDescriptionStateDTO::CreateMinimal(
					json!({ "value": Identifier }),

					Identifier.to_string(),

					Version.to_string(),

					"test".to_string(),
				)
				.expect("minimal extension description")
			};

		// Oracle: extensionDescriptionRegistry.ts:65-91 (`_initialize` builds
		// the identifier map from the descriptions, which is empty for an
		// empty input), :209-211 (`containsExtension`), :218-232
		// (`getAllExtensionDescriptions` and `getExtensionDescription`, the
		// latter returning undefined for an unknown id).
		Checks.push(Verify(
			"empty-registry-has-no-extensions",

			Registry,

			Family,

			|| {
				let State = ScannedExtensionsState::default();

				assert_eq!(State.Count(), 0);

				assert!(State.GetAll().is_empty());

				assert!(!State.Contains("a"));

				assert!(State.Get("a").is_none());
			},
		));

		// Oracle: extensionDescriptionRegistry.test.ts:35-53 (an
		// `IExtensionDescription` carries identifier, name, version and
		// publisher) and extensionDescriptionRegistry.ts:73-89, :218-232 (each
		// description is stored under its identifier and read back by
		// `getExtensionDescription`/`getAllExtensionDescriptions`).
		Checks.push(Verify(
			"add-or-update-registers-extension-metadata",

			Registry,

			Family,

			|| {
				let State = ScannedExtensionsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"pub.alpha".to_string(),

							Description("pub.alpha", "1.0.0"),
						)
						.await;

					assert_eq!(State.Count(), 1);

					assert!(State.Contains("pub.alpha"));

					assert!(!State.Contains("pub.missing"));

					let Stored =
						State.Get("pub.alpha").expect("stored extension");

					assert_eq!(
						Stored.Identifier,

						json!({ "value": "pub.alpha" })
					);

					assert_eq!(Stored.Name, "pub.alpha");

					assert_eq!(Stored.Version, "1.0.0");

					assert_eq!(Stored.Publisher, "test");

					assert!(State.Get("pub.missing").is_none());

					let All = State.GetAll();

					assert_eq!(All.len(), 1);

					assert_eq!(
						All.get("pub.alpha")
							.map(|Extension| { Extension.Version.as_str() }),

						Some("1.0.0")
					);
				});
			},
		));

		// Oracle: extensionDescriptionRegistry.test.ts:16-33 (`allow removing
		// and adding the same extension at a different version`: after
		// `deltaExtensions([extensionA2], [idA])` the registry's full listing
		// is `[extensionA2]`) and extensionDescriptionRegistry.ts:103-118
		// (`deltaExtensions` removes first, then adds the replacement).
		Checks.push(Verify(
			"remove-then-add-same-identifier-at-new-version",

			Registry,

			Family,

			|| {
				let State = ScannedExtensionsState::default();

				Run(async {
					State
						.AddOrUpdate("a".to_string(), Description("a", "1.0.0"))
						.await;

					assert_eq!(
						State.Get("a").map(|Extension| Extension.Version),

						Some("1.0.0".to_string())
					);

					State.Remove("a").await;

					assert_eq!(State.Count(), 0);

					assert!(!State.Contains("a"));

					assert!(State.Get("a").is_none());

					State
						.AddOrUpdate("a".to_string(), Description("a", "2.0.0"))
						.await;

					assert_eq!(State.Count(), 1);

					let All = State.GetAll();

					assert_eq!(All.len(), 1);

					assert_eq!(
						All.get("a")
							.map(|Extension| Extension.Version.as_str()),

						Some("2.0.0")
					);
				});
			},
		));

		// Oracle: extensionDescriptionRegistry.ts:420-423 (`removeExtensions`
		// filters out only the identifiers listed for removal) and :103-109
		// (`deltaExtensions` applies the removals before adding). Removing one
		// extension leaves every other extension in the registry; removing an
		// unknown identifier is a no-op.
		Checks.push(Verify(
			"remove-drops-only-target-extension",

			Registry,

			Family,

			|| {
				let State = ScannedExtensionsState::default();

				Run(async {
					for Identifier in ["pub.alpha", "pub.beta", "pub.gamma"] {
						State
							.AddOrUpdate(
								Identifier.to_string(),

								Description(Identifier, "1.0.0"),
							)
							.await;
					}

					assert_eq!(State.Count(), 3);

					State.Remove("pub.beta").await;

					assert_eq!(State.Count(), 2);

					assert!(!State.Contains("pub.beta"));

					assert!(State.Get("pub.beta").is_none());

					assert!(State.Contains("pub.alpha"));

					assert!(State.Contains("pub.gamma"));

					let All = State.GetAll();

					assert_eq!(All.len(), 2);

					assert!(All.contains_key("pub.alpha"));

					assert!(All.contains_key("pub.gamma"));

					// Removing an absent identifier is a no-op.
					State.Remove("pub.missing").await;

					assert_eq!(State.Count(), 2);

					assert!(State.Contains("pub.alpha"));

					assert!(State.Contains("pub.gamma"));
				});
			},
		));

		// Oracle: extensionDescriptionRegistry.ts:93-101 (`set` replaces the
		// whole description list and re-initializes the map, incrementing the
		// version id) and :65-91 (the map is rebuilt from the new list only).
		// `SetAll` therefore replaces the scanned table rather than merging
		// with it; an empty replacement leaves an empty registry, and the state
		// remains usable afterwards.
		Checks.push(Verify(
			"set-all-replaces-the-registry",

			Registry,

			Family,

			|| {
				let State = ScannedExtensionsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"old.alpha".to_string(),

							Description("old.alpha", "1.0.0"),
						)
						.await;

					State
						.AddOrUpdate(
							"old.beta".to_string(),

							Description("old.beta", "1.0.0"),
						)
						.await;

					assert_eq!(State.Count(), 2);

					State
						.SetAll(BBTreeMap::from([
							(
								"new.x".to_string(),

								Description("new.x", "2.0.0"),
							),

							(
								"new.y".to_string(),

								Description("new.y", "3.0.0"),
							),
						]))
						.await;

					assert_eq!(State.Count(), 2);

					assert!(!State.Contains("old.alpha"));

					assert!(!State.Contains("old.beta"));

					assert!(State.Get("old.alpha").is_none());

					assert!(State.Get("old.beta").is_none());

					assert_eq!(
						State.Get("new.x").map(|Extension| Extension.Version),

						Some("2.0.0".to_string())
					);

					assert_eq!(
						State.Get("new.y").map(|Extension| Extension.Version),

						Some("3.0.0".to_string())
					);

					State.SetAll(BBTreeMap::new()).await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());

					assert!(!State.Contains("new.x"));

					State
						.AddOrUpdate(
							"after.clear".to_string(),

							Description("after.clear", "4.0.0"),
						)
						.await;

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State
							.Get("after.clear")
							.map(|Extension| Extension.Version),

						Some("4.0.0".to_string())
					);
				});
			},
		));

		// Oracle: extensionDescriptionRegistry.ts:65-91 (`_initialize` on an
		// empty list yields an empty identifier map) and :93-101 (`set([])`
		// rebuilds the registry from the empty list). Clearing drops every
		// scanned extension, and the registry remains usable for a later scan.
		Checks.push(Verify(
			"clear-drops-every-extension",

			Registry,

			Family,

			|| {
				let State = ScannedExtensionsState::default();

				Run(async {
					for Identifier in ["clear.alpha", "clear.beta"] {
						State
							.AddOrUpdate(
								Identifier.to_string(),

								Description(Identifier, "1.0.0"),
							)
							.await;
					}

					assert_eq!(State.Count(), 2);

					State.Clear().await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());

					assert!(!State.Contains("clear.alpha"));

					assert!(!State.Contains("clear.beta"));

					assert!(State.Get("clear.alpha").is_none());

					State
						.AddOrUpdate(
							"clear.gamma".to_string(),

							Description("clear.gamma", "1.1.0"),
						)
						.await;

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State
							.Get("clear.gamma")
							.map(|Extension| Extension.Version),

						Some("1.1.0".to_string())
					);
				});
			},
		));

		Suite::new("VSCode::ScannedExtensions", Family, Checks)
	}

	#[cfg(not(feature = "ReactorExtensionState"))]
	{
		Suite::new(
			"VSCode::ScannedExtensions",

			Family,

			vec![Check::Unsupported(
				"VSCode::ScannedExtensions::Registry/feature-off",

				"VSCode::ScannedExtensions::Registry",

				Family,

				"ReactorExtensionState not compiled: no scanned-extension registry reactor is available to exercise",
			)],
		)
	}
}

use bbtree::unsync::BBTreeMap;
