//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter: route extensions commands
//!
//! ## Contract
//!
//! - `route(<ApplicationHandle>, <RunTime>, <Command>, <Arguments>) ->
//!   Option<Result<Value, String>>`: routes extension commands, including
//!   `extensions:getAll`, `:get`, `:isActive`, `:getInstalled`,
//!   `:scanSystemExtensions`, `:scanUserExtensions`, `:activate`, `:install`,
//!   `:uninstall`, `:getManifest`, `:reinstall`, `:updateMetadata`,
//!   `:getUninstalled`, `:query`, `:getExtensions`, `:getRecommendations`,
//!   `:search`, `:getCoreTranslation`, `:download`,
//!   `:getExtensionsControlManifest`, `:resetPinnedStateForAllUserExtensions`,
//!   `:setDisabled`, `:getTargetPlatform`, `:installFromGallery`,
//!   `:installGalleryExtensions`, `:uninstallExtensions`,
//!   `:toggleApplicationScope`, `:copyExtensions`, `:cleanUp`, `:zip`,
//!   `:installFromLocation`, `:setEnabled` and the tips/profile variants.
//! - `MUST` rewrite `scanSystemExtensions`/`scanUserExtensions` to
//!   `getInstalled` with type 0/1 and send gallery work through
//!   `ExtensionManagement::Gallery`.
//! - Refuses `extensions:download` and `extensions:installFromLocation` with a
//!   missing identifier/location error (mechanism: `Result`).
//! - Refuses unknown commands with `None` (mechanism: `Lookup!` fallback).
//! - `extensions:activate` returns `null` for an empty or disabled id. It
//!   otherwise calls `MountainEnvironment::ActivateExtension(id)`, which sends
//!   the exact-id Cocoon `$activate` request and records `Registered ->
//!   Activating -> Activated/Failed`. Only when that exact request fails does
//!   it fall back to `$activateByEvent` with `{"activationEvent": <event>}` as
//!   a request for each activation event the extension's scanned manifest
//!   declares (`*` only when none is declared or the extension is unknown), so
//!   unrelated extensions sharing an activation event are not activated in the
//!   normal path. A declared-event fallback that delivered at least one event
//!   answers the discard ack and records `Activating`; when the exact request
//!   failed and the fallback failed or only synthesized `*`, the channel
//!   answers an `Err` naming the extension, the `$activate` cause and the
//!   fallback failure (or the unattributable wildcard delivery) instead of
//!   hiding the failure.
//! - `extensions:updateMetadata(<local>, <metadata>, ...)` merges the metadata
//!   object into the process-local `FeatureState::ExtensionMetadata` store
//!   keyed by the local extension id and answers the local envelope overlaid
//!   with the stored metadata (or the merged object when no envelope was sent).
//!   A non-null third argument (the profile location) is retained on the
//!   metadata object as `profileLocation` when the payload does not name one.
//!   Refuses a missing identifier or a non-object metadata payload (mechanism:
//!   `Result`).
//! - `extensions:getInstalled` overlays the stored metadata onto every
//!   `ILocalExtension` it returns, keyed by `identifier.id`, so `pinned`,
//!   `preRelease`, `publisherId`, `uuid` and `installedTimestamp` survive the
//!   update.
//! - `extensions:search(<text>, <pageSize>, <offset>, [sortBy, sortOrder,
//!   category, targetPlatform])` also accepts an options object in slot 3 or as
//!   the only argument, and forwards sort, filter and platform options to
//!   `Gallery::Search_With`. A `category:<value>` (or quoted
//!   `category:"<value>"`) term in the text is extracted into the category
//!   filter and removed from the free-text query; `tag:<value>` terms filter
//!   the page by the extension detail tags and `featured` is refused by the
//!   gallery owner because Open VSX has no featured set.
//! - Every `extensions:search`/`:query`/`:getExtensions`/`:download` argument
//!   object is also read for `productVersion` (string or `{ version }`),
//!   `preRelease`/`includePreRelease`, `compatible`, `exclude` (identifiers
//!   removed from a search page), `source` (diagnostic request source) and
//!   `verifySignature`/`donotVerifySignature` through
//!   `Gallery::Query_Options::From_Args`, and the resulting options are passed
//!   to `Gallery::Search_With_Options`/`Query_With_Options`/
//!   `Query_Latest_Options`/`Download_With_Options` so `engines.vscode`
//!   compatibility, pre-release selection, exclusions and download signature
//!   verification can be evaluated.
//! - `extensions:query`/`extensions:getExtensions` accept an optional options
//!   object in argument 2 whose `targetPlatform` selects the platform asset
//!   through `Gallery::Query_With`/`Query_Latest`; an absent value selects the
//!   host platform. A single id returns the full version history; multiple ids
//!   return only the primary version per row.
//! - `extensions:download` and `extensions:installFromGallery` pass the
//!   extension envelope's `properties.targetPlatform` (or top-level
//!   `targetPlatform`), or `extensions:download`'s third string argument, to
//!   `Gallery::Download_With_Options` so a platform-specific extension gets its
//!   matching asset. A registry-published signature archive (`.sigzip`) is
//!   verified against the downloaded VSIX before it is cached; a true
//!   `donotVerifySignature` boolean in a later argument or the options object
//!   turns that check off. A failed signature check fails the download and
//!   removes the staged VSIX.
//! - `extensions:resetPinnedStateForAllUserExtensions(<pinned>)` writes the
//!   given `pinned` boolean into the metadata store for every scanned user
//!   extension (built-ins are skipped).
//! - `extensions:setDisabled(<value>[, <scope>])` parses the wire list and
//!   writes it through `Enablement::SetDisabledScoped`; a second argument of
//!   `true`, `1` or `"workspace"` targets the workspace memento instead of the
//!   global one, then `Sync` diffs the effective set for Cocoon.
//! - `extensions:setEnabled(<value>[, <scope>])` is the mirror write for the
//!   `extensionsIdentifiers/enabled` override list through
//!   `Enablement::SetEnabledScoped` (same scope mapping and `Sync`). The Rest
//!   enablement bridge forwards the `extensionsIdentifiers/enabled` storage key
//!   to this command.
//! - `extensions:toggleApplicationScope(<local>, <profileLocation>)` flips
//!   `isApplicationScoped` on the envelope and stores it in the metadata store;
//!   the second argument (the profile's `extensionsResource` URI) selects the
//!   profile `extensions.json` manifest where the entry's membership is
//!   recorded (removed from the sending profile and added to the shared default
//!   profile manifest when it moves to the application scope); built-ins and
//!   language packs (non-empty `manifest.contributes.localizations`) are
//!   returned unchanged.
//! - `extensions:installGalleryExtensions` answers one
//!   `InstallExtensionResult`-shaped row per item (`identifier`, `operation`,
//!   `profileLocation`, `source`, plus `local` or `error`).
//! - `extensions:installExtensionsFromProfile(<identifiers>, <fromProfile>,
//!   <toProfile>)` reads the source profile's `extensions.json` membership
//!   manifest, adds each matching entry's membership to the target profile's
//!   manifest (the extension files stay in the shared user extension root) and
//!   answers one `ILocalExtension`-shaped envelope per installed extension; a
//!   missing/invalid location answers `[]` and a manifest write gap is an error.
//! - `extensions:getRecommendations` answers the product-configured
//!   recommendation identifiers as a JSON array of strings
//!   (`ProductRecommendations::Fn`); `[]` when the product names none.
//! - `extensions:getConfigBasedTips` / `:getImportantExecutableBasedTips` /
//!   `:getOtherExecutableBasedTips` route into the one
//!   `ExtensionTipsService::Route` owner, which reads the product's
//!   `configBasedExtensionTips`/`exeBasedExtensionTips` and answers the
//!   workbench tip rows (empty lists when the product configures none).
//! - `extensions:getCoreTranslation(<extension>, <languageId>)` looks up the
//!   locale's `Microsoft.VisualStudio.Code.Translation.<LOCALE>` asset on the
//!   extension's gallery row and answers the parsed translation JSON, or
//!   `null` when the extension, asset, fetch or parse is unavailable; a
//!   missing identifier or language id is a parameter error.
//!
//! ## Limits
//!
//! - `extensions:uninstallExtensions` returns the last uninstall error and does
//!   not roll back earlier successful uninstalls.
//! - `extensions:updateMetadata` metadata (`pinned`, `preRelease`,
//!   `publisherId`, `uuid`, `installedTimestamp` and the scope flags) is
//!   persisted through `Enablement::Metadata::Merge_Profile` to
//!   `<FiddeeRoot>/extensions.metadata.json` in addition to the in-memory
//!   overlay, and the `getInstalled` cache generation is bumped. When the third
//!   argument (or the metadata object's `profileLocation`) names a profile, a
//!   second profile-scoped entry keyed `<id>@<location>` is written beside the
//!   base entry; `Metadata::Apply_With_Profile` selects it for overlays that
//!   know the profile, while the profile-agnostic scan overlay keeps using the
//!   base entry.
//! - The `getInstalled` overlay merges top-level fields only; nested metadata
//!   objects replace the envelope field whole.
//! - `extensions:activate` records `Failed` with `error` in
//!   `Feature.MainThread.Services.Extensions` for an exact `$activate`
//!   failure. The declared-event fallback can activate another extension that
//!   shares an activation event; its asynchronous activation result is not
//!   awaited, so a delivered declared-event fallback records `Activating` and
//!   answers the ack. A synthesized `*` fallback never overwrites the recorded
//!   `Failed` state and its delivery is reported as an unconfirmed activation
//!   error.
//! - `getUninstalled` still refuses with an explicit `Err`: the legacy channel
//!   reads a cross-profile uninstalled registry, and no profile or
//!   uninstalled-extension record is modelled (uninstall drops the scanner
//!   entry and metadata). The remaining periphery channels are implemented from
//!   modelled sources; with no product recommendations/tips data they answer
//!   `[]` (the truthful empty answer, like upstream), and `getCoreTranslation`
//!   answers `null` when no translation asset exists.
//!   `installExtensionsFromProfile` copies directories only: it does not
//!   read/write per-profile persisted metadata and returns `[]` when the source
//!   location is not a directory.
//! - `toggleApplicationScope` flips `isApplicationScoped` on the envelope and
//!   metadata only; it does not copy the extension between profile locations
//!   (profiles are not modelled). `resetPinnedStateForAllUserExtensions` only
//!   updates extensions present in the scanner registry.

pub mod Routing;

pub mod Query;

pub mod Identity;

pub mod Envelope;

#[cfg(test)]
mod Test {
	/// A `category:` term moves out of the free-text query.
	#[test]
	fn extracts_category_filter_from_search_text() {
		let (Query, Category) =
			Search_Filters::Extract_Category("category:themes git");

		assert_eq!(Query, "git");

		assert_eq!(Category.as_deref(), Some("themes"));
	}

	/// The positional `[text, pageSize, offset, sortBy, sortOrder, platform]`
	/// shape maps numeric sort order and a platform-only trailing slot.
	#[test]
	fn parses_positional_search_options() {
		let (Query, Size, Offset, SortBy, SortOrder, Category, TargetPlatform) =
			Search_Arguments(&[
				json!("git"),

				json!(25),

				json!(10),

				json!("InstallCount"),

				json!(2),

				json!("win32-x64"),
			]);

		assert_eq!(Query, "git");

		assert_eq!(Size, 25);

		assert_eq!(Offset, 10);

		assert_eq!(SortBy, "InstallCount");

		assert_eq!(SortOrder, "desc");

		assert_eq!(Category, "");

		assert_eq!(TargetPlatform, "win32-x64");
	}

	/// Profile extension identifiers accept bare strings and `id`/`identifier`
	/// envelopes, flat or inside one array.
	#[test]
	fn extracts_profile_extension_identifiers() {
		assert_eq!(
			IDs_From_Args(&[
				json!("pub.one"),

				json!({ "id": "pub.two" }),

				json!({ "identifier": { "id": "pub.three" } }),

				json!([{ "id": "pub.four" }]),
			]),

			vec![
				"pub.one".to_string(),

				"pub.two".to_string(),

				"pub.three".to_string(),

				"pub.four".to_string(),
			]
		);
	}

	use serde_json::json;

	use super::{
		Envelope::{
			Copy_Directory::Fn as Copy_Directory,
			Install_From_Gallery::Fn as Install_From_Gallery,
			Local_Envelope::Fn as Local_Envelope,
			Overlay_Metadata::Fn as Overlay_Metadata,
		},
		Identity::{
			ID_From_Value::Fn as ID_From_Value,
			IDs_From_Args::Fn as IDs_From_Args,
			Scope_Is_Workspace::Fn as Scope_Is_Workspace,
			Version_From_Args::Fn as Version_From_Args,
		},
		Query::{
			Looks_Like_Platform::Fn as Looks_Like_Platform,
			Platform_Target::Fn as Platform_Target,
			Search_Arguments::Fn as Search_Arguments,
			Sort_Order_Text::Fn as Sort_Order_Text,
		},
		Routing::route::Fn as route,
	};

	use crate::ExtensionManagement::Gallery::Options::Search_Filters;
}
