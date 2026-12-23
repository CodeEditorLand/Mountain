//! # LibraryMountain::IPC::WindServiceHandlers::Extensions::ExtensionsRouter: route extensions commands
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
//!   normal path.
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
//!   filter and removed from the free-text query.
//! - Every `extensions:search`/`:query`/`:getExtensions`/`:download` argument
//!   object is also read for `productVersion` (string or `{ version }`),
//!   `preRelease`/`includePreRelease` and `compatible` through
//!   `Gallery::Query_Options::From_Args`, and the resulting options are passed
//!   to `Gallery::Search_With_Options`/`Query_With_Options`/
//!   `Query_Latest_Options`/`Download_With_Options` so `engines.vscode`
//!   compatibility and pre-release selection can be evaluated.
//! - `extensions:query`/`extensions:getExtensions` accept an optional options
//!   object in argument 2 whose `targetPlatform` selects the platform asset
//!   through `Gallery::Query_With`/`Query_Latest`; an absent value selects the
//!   host platform. A single id returns the full version history; multiple ids
//!   return only the primary version per row.
//! - `extensions:download` and `extensions:installFromGallery` pass the
//!   extension envelope's `properties.targetPlatform` (or top-level
//!   `targetPlatform`), or `extensions:download`'s third string argument, to
//!   `Gallery::Download_With` so a platform-specific extension gets its
//!   matching asset.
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
//!   built-ins and language packs (non-empty
//!   `manifest.contributes.localizations`) are returned unchanged.
//! - `extensions:installGalleryExtensions` answers one
//!   `InstallExtensionResult`-shaped row per item (`identifier`, `operation`,
//!   `profileLocation`, `source`, plus `local` or `error`).
//! - `extensions:installExtensionsFromProfile(<identifiers>, <fromProfile>,
//!   <toProfile>)` copies the matching extension directories from the source
//!   profile location into the target location and answers one
//!   `ILocalExtension`-shaped envelope per copied or already-present extension;
//!   a missing/invalid location answers `[]` and a copy failure is an error.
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
//! - `extensions:activate` still returns `null` even when both the exact
//!   `$activate` request and the `$activateByEvent` fallback fail; the failure
//!   is recorded as `Failed` with `error` in
//!   `Feature.MainThread.Services.Extensions` and logged, not surfaced on the
//!   channel. The event fallback can activate another extension that shares a
//!   declared activation event; when the fallback had to synthesize `*` (no
//!   declared events or unknown extension) it does not overwrite the recorded
//!   `Failed` state with `Activating`, because no targeted extension is known
//!   to be activated.
//! - Several workbench channels have no backing feed or profile scope and
//!   refuse with an explicit `Err` naming the missing backend instead of
//!   returning an empty result: `getUninstalled` (no cross-profile registry),
//!   `getRecommendations` (no registry feed), the tips channels (no tips
//!   provider) and `getCoreTranslation` (language-pack translation assets are
//!   resolved by the gallery substitute, not this channel).
//!   `installExtensionsFromProfile` copies directories only: it does not
//!   read/write per-profile persisted metadata and returns `[]` when the source
//!   location is not a directory.
//! - `toggleApplicationScope` flips `isApplicationScoped` on the envelope and
//!   metadata only; it does not copy the extension between profile locations
//!   (profiles are not modelled). `resetPinnedStateForAllUserExtensions` only
//!   updates extensions present in the scanner registry.

use std::sync::Arc;

use Common::ExtensionManagement::Trait as _;
use serde_json::{Value, json};

use super::*;
use crate::{
	ApplicationState::State::FeatureState::ExtensionMetadata,
	IPC::WindServiceHandlers::{
		Extension::{
			ExtensionGetManifest,
			ExtensionInstall,
			ExtensionUninstall,
		},
		Extensions::{
			ExtensionsGet::Fn as ExtensionsGet,
			ExtensionsGetAll::Fn as ExtensionsGetAll,
			ExtensionsGetInstalled::Fn as ExtensionsGetInstalled,
			ExtensionsIsActive::Fn as ExtensionsIsActive,
		},
		Utilities::{JSONValueHelpers::ArgString, PathExtraction},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Recursively copies `From` into `To`, creating `To` when missing.
fn Copy_Directory(
	From:&std::path::Path,

	To:&std::path::Path,
) -> Result<(), String> {
	std::fs::create_dir_all(To).map_err(|Error| {
		format!("extensions:copyExtensions: create {}: {Error}", To.display())
	})?;

	let Entries = std::fs::read_dir(From).map_err(|Error| {
		format!("extensions:copyExtensions: read {}: {Error}", From.display())
	})?;

	for Entry in Entries.flatten() {
		let Source = Entry.path();

		let Target = To.join(Entry.file_name());

		match Entry.file_type() {
			Ok(Kind) if Kind.is_dir() => Copy_Directory(&Source, &Target)?,

			Ok(_) => {
				std::fs::copy(&Source, &Target).map_err(|Error| {
					format!(
						"extensions:copyExtensions: copy {}: {Error}",
						Source.display()
					)
				})?;
			},

			Err(Error) => {
				return Err(format!(
					"extensions:copyExtensions: stat {}: {Error}",
					Source.display()
				));
			},
		}
	}

	Ok(())
}

/// Builds an `ILocalExtension`-shaped envelope for one extension directory
/// copied by `installExtensionsFromProfile`.
fn Local_Envelope(
	ID:&str,

	Directory:&std::path::Path,

	mut Manifest:Value,
) -> Value {
	let Location = crate::VSCode::base::common::uri::URI::revive::Fn(Some(
		&Value::String(crate::VSCode::base::common::uri::URI::file::URL(
			Directory,
		)),
	));

	if let Value::Object(ref mut Fields) = Manifest {
		Fields.insert("extensionLocation".to_string(), Location.clone());
	}

	json!({
		"forceAutoUpdate": false,
		"hasPreReleaseVersion": false,
		"identifier": { "id": ID },
		"isApplicationScoped": false,
		"isBuiltin": false,
		"isMachineScoped": false,
		"isPreReleaseVersion": false,
		"isValid": true,
		"isWorkspaceScoped": false,
		"location": Location,
		"manifest": Manifest,
		"pinned": false,
		"preRelease": false,
		"private": false,
		"publisherId": Value::Null,
		"size": 0,
		"source": "vsix",
		"targetPlatform": "undefined",
		"type": 1,
		"updated": false,
		"validations": [],
	})
}

/// Every extension identifier an argument list names: bare strings, `id`
/// fields or `identifier.id` envelopes (flat or inside one array).
fn IDs_From_Args(Arguments:&[Value]) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Each in Arguments {
		match Each {
			Value::String(ID) => Out.push(ID.clone()),

			Value::Array(Items) => {
				for Item in Items {
					match Item {
						Value::String(ID) => Out.push(ID.clone()),

						Other => {
							if let Some(ID) = Id_From_Value(Other) {
								Out.push(ID);
							}
						},
					}
				}
			},

			Other => {
				if let Some(ID) = Id_From_Value(Other) {
					Out.push(ID);
				}
			},
		}
	}

	Out
}

/// The extension identifier one value names: a string, its `id` field, its
/// `identifier.id` envelope or an `extension` wrapper around any of those.
pub(crate) fn Id_From_Value(Value:&Value) -> Option<String> {
	match Value {
		Value::String(ID) => Some(ID.clone()),

		Other => {
			if let Some(ID) = Other.get("id").and_then(Value::as_str) {
				return Some(ID.to_string());
			}

			if let Some(ID) = Other
				.get("identifier")
				.and_then(|Identifier| Identifier.get("id"))
				.and_then(Value::as_str)
			{
				return Some(ID.to_string());
			}

			Other.get("extension").and_then(Id_From_Value)
		},
	}
}

/// Overlays the stored extension metadata (`pinned`, `preRelease`,
/// `publisherId`, `uuid`, ...) onto each `ILocalExtension` of a
/// `getInstalled` response, keyed by the envelope's `identifier.id`.
fn Overlay_Metadata(Response:Value) -> Value {
	match Response {
		Value::Array(Entries) => {
			Value::Array(
				Entries
					.into_iter()
					.map(|mut Entry| {
						if let Some(ID) = Id_From_Value(&Entry) {
							if let Some(Value::Object(Stored)) =
								ExtensionMetadata::Get(&ID.to_lowercase())
							{
								if let Value::Object(ref mut Fields) = Entry {
									for (Key, Override) in Stored {
										Fields.insert(Key, Override);
									}
								}
							}
						}

						Entry
					})
					.collect(),
			)
		},

		Other => Other,
	}
}

/// The version one download argument names: a bare string in the second slot
/// or the `version` field of an extension envelope.
fn Version_From_Args(Arguments:&[Value]) -> String {
	match Arguments.get(1) {
		Some(Value::String(Version)) => Version.clone(),

		_ => {
			Arguments
				.first()
				.and_then(|Each| Each.get("version"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},
	}
}

/// The text of a string argument, or the empty string for any other shape.
fn Text_Of(Value:&Value) -> String { Value.as_str().unwrap_or("").to_string() }

/// The sort order of an argument: a VS Code enum name, `asc`/`desc`, or the
/// numeric `SortOrder` value (`1` ascending, `2` descending).
fn Sort_Order_Text(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => {
			match Number.as_u64() {
				Some(1) => String::from("asc"),

				Some(2) => String::from("desc"),

				_ => String::new(),
			}
		},

		_ => String::new(),
	}
}

/// Whether a string looks like a VS Code `TargetPlatform` value rather than a
/// category name; lets a positional `[..., category, targetPlatform]` list
/// also accept `[..., targetPlatform]` without the category slot.
fn Looks_Like_Platform(Text:&str) -> bool {
	let Lower = Text.trim().to_lowercase();

	matches!(Lower.as_str(), "universal" | "undefined" | "web")
		|| ["win32-", "darwin-", "linux-", "alpine-", "freebsd-"]
			.iter()
			.any(|Prefix| Lower.starts_with(*Prefix))
}

/// Extracts a workbench `category:<value>` (or `category:"<value>"`) filter
/// from the free-text query, returning the remaining text and the category.
/// The workbench's substitute gallery forwards the raw text, so Mountain
/// parses the filter itself instead of sending `category:themes` as a search
/// term.
fn Extract_Category(Text:&str) -> (String, Option<String>) {
	let Lower = Text.to_ascii_lowercase();

	let Some(Index) = Lower.find("category:") else {
		return (Text.to_string(), None);
	};

	let Start = Index + "category:".len();

	let Rest = &Text[Start..];

	let (Category, End) = match Rest.strip_prefix('"') {
		Some(Quoted) => {
			match Quoted.find('"') {
				Some(Close) => {
					(Quoted[..Close].to_string(), Start + 1 + Close + 1)
				},

				None => (Quoted.to_string(), Text.len()),
			}
		},

		None => {
			let End = Rest
				.find(char::is_whitespace)
				.map(|Offset| Start + Offset)
				.unwrap_or(Text.len());

			(Rest[..End - Start].to_string(), End)
		},
	};

	let Remaining = format!("{} {}", &Text[..Index], &Text[End..]);

	let Remaining = Remaining.split_whitespace().collect::<Vec<_>>().join(" ");

	(Remaining, Some(Category))
}

/// The search query, paging and optional options of `extensions:search`.
/// Accepts the workbench substitute's positional `[text, pageSize, offset]`
/// shape, optional trailing `[sortBy, sortOrder, category, targetPlatform]`
/// values (or an options object in slot 3), or one options object first
/// (`text`/`query`, `pageSize`/`size`, `offset`, `sortBy`, `sortOrder`,
/// `category`, `targetPlatform`).
fn Search_Arguments(
	Arguments:&[Value],
) -> (String, u64, u64, String, String, String, String) {
	if let Some(Value::Object(Options)) = Arguments.first() {
		let Query = Options
			.get("text")
			.or_else(|| Options.get("query"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Size = Options
			.get("pageSize")
			.or_else(|| Options.get("size"))
			.and_then(Value::as_u64)
			.unwrap_or(20);

		let Offset = Options.get("offset").and_then(Value::as_u64).unwrap_or(0);

		let SortBy = Options.get("sortBy").map(Text_Of).unwrap_or_default();

		let SortOrder =
			Options.get("sortOrder").map(Sort_Order_Text).unwrap_or_default();

		let Category = Options
			.get("category")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let TargetPlatform = Options
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let (Query, Extracted_Category) = Extract_Category(&Query);

		let Category = match Category.trim().is_empty() {
			true => Extracted_Category.unwrap_or_default(),

			false => Category,
		};

		return (
			Query,
			Size,
			Offset,
			SortBy,
			SortOrder,
			Category,
			TargetPlatform,
		);
	}

	let Query = ArgString(Arguments, 0);

	let Size = Arguments.get(1).and_then(Value::as_u64).unwrap_or(20);

	let Offset = Arguments.get(2).and_then(Value::as_u64).unwrap_or(0);

	let (SortBy, SortOrder, Category, TargetPlatform) = match Arguments.get(3) {
		Some(Value::Object(Options)) => {
			(
				Options.get("sortBy").map(Text_Of).unwrap_or_default(),
				Options
					.get("sortOrder")
					.map(Sort_Order_Text)
					.unwrap_or_default(),
				Options
					.get("category")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Options
					.get("targetPlatform")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		Some(Each) => {
			(
				Text_Of(Each),
				Arguments.get(4).map(Sort_Order_Text).unwrap_or_default(),
				Arguments
					.get(5)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Arguments
					.get(6)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		None => (String::new(), String::new(), String::new(), String::new()),
	};

	// A positional caller may omit the category slot and pass the platform
	// directly after `sortOrder`.
	let (Category, TargetPlatform) =
		match Arguments.get(6).is_none() && Looks_Like_Platform(&Category) {
			true => (String::new(), Category),

			false => (Category, TargetPlatform),
		};

	let (Query, Extracted_Category) = Extract_Category(&Query);

	let Category = match Category.trim().is_empty() {
		true => Extracted_Category.unwrap_or_default(),

		false => Category,
	};

	(Query, Size, Offset, SortBy, SortOrder, Category, TargetPlatform)
}

/// The current platform in VS Code's `TargetPlatform` spelling
/// (`darwin-arm64`, `win32-x64`, `linux-x64`, ...).
fn Platform_Target() -> String {
	crate::ExtensionManagement::Gallery::Current_TargetPlatform()
}

/// Whether a scope argument names the workspace scope (`true`, `1` or
/// `"workspace"`). Every other shape targets the global memento.
fn Scope_Is_Workspace(Value:Option<&Value>) -> bool {
	Value
		.map(|Each| {
			match Each {
				Value::Bool(Flag) => *Flag,

				Value::Number(Number) => Number.as_i64() == Some(1),

				Value::String(Text) => Text.eq_ignore_ascii_case("workspace"),

				_ => false,
			}
		})
		.unwrap_or(false)
}

/// Download one gallery extension's VSIX and install it through the local
/// VSIX path; answers the `ILocalExtension` envelope `ExtensionInstall`
/// returns.
async fn Install_From_Gallery(
	Extension:&Value,

	ApplicationHandle:&tauri::AppHandle,

	RunTime:&Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	let Identifier = Id_From_Value(Extension).ok_or_else(|| {
		String::from(
			"extensions:installFromGallery requires an extension identifier",
		)
	})?;

	dev_log!(
		"extensions",
		"extensions:installFromGallery downloading and installing {}",
		Identifier
	);

	// `ExtensionInstall` owns the gallery-identifier branch (including
	// `properties.targetPlatform` selection), so hand it the original
	// `IGalleryExtension` envelope rather than a pre-downloaded URI.
	ExtensionInstall::Fn(
		ApplicationHandle.clone(),
		RunTime.clone(),
		vec![Extension.clone()],
	)
	.await
}

/// Routes extensions commands. Returns Some(result) for handled commands,
/// None otherwise (caller falls through to next dispatch arm).
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Vocabulary::IPC::Extensions_Get_All => Some(ExtensionsGetAll(RunTime.clone()).await),

			Store::Vocabulary::IPC::Extensions_Get => {
				Some(ExtensionsGet(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Extensions_Is_Active => {
				Some(ExtensionsIsActive(RunTime.clone(), Arguments).await)
			},

			// `extensions:activate(extensionID)` - prefer the exact
			// `$activate(id, reason)` request so only this extension (and its
			// dependencies) is activated; fall back to `$activateByEvent` for
			// the extension's declared events (or `*` when none) only when the
			// exact request fails, so unrelated extensions sharing an event are
			// not activated in the normal path.
			Store::Vocabulary::IPC::Extensions_Activate => {
				let ExtensionID = ArgString(&Arguments, 0);

				dev_log!("extensions", "extensions:activate id={}", ExtensionID);

				if ExtensionID.is_empty() {
					Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
				} else if crate::ExtensionManagement::Enablement::IsDisabled(
					&RunTime.Environment,
					&ExtensionID,
				) {
					dev_log!(
						"extensions",

						"extensions:activate refused (disabled): {}",

						ExtensionID
					);

					Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
				} else {
					// Exact activation first: `ActivateExtension` sends
					// `$activate` with the real extension id and records
					// Registered -> Activating -> Activated/Failed.
					let Exact = RunTime
						.Environment
						.ActivateExtension(ExtensionID.clone())
						.await;

					if let Err(Error) = Exact {
						dev_log!(
							"extensions",

							"extensions:activate {} -> $activate failed ({}); \
							 falling back to $activateByEvent",

							ExtensionID,

							Error
						);

						let Scanned = &RunTime
							.Environment
							.ApplicationState
							.Extension
							.ScannedExtensions;

						let Declared = match Scanned.Get(&ExtensionID) {
							Some(Description) => Description.ActivationEvents,

							None => Scanned
								.GetAll()
								.into_iter()
								.find(|(Key, _)| {
									Key.eq_ignore_ascii_case(&ExtensionID)
								})
								.and_then(|(_, Description)| {
									Description.ActivationEvents
								}),
						};

						let mut Events:Vec<String> = match Declared {
							Some(List) => List
								.into_iter()
								.filter(|Event| !Event.trim().is_empty())
								.collect(),

							None => Vec::new(),
						};

						let SynthesizedWildcard = Events.is_empty();

						if SynthesizedWildcard {
							Events.push("*".to_string());
						}

						let mut DeliveredEvents:Vec<String> = Vec::new();

						for Event in Events {
							dev_log!(
								"extensions",

								"extensions:activate {} -> $activateByEvent({})",

								ExtensionID,

								Event
							);

							// `$activateByEvent` is a request route in Cocoon
							// (`ReverseRequests`), not a notification, so the
							// fallback must use SendRequest; a notification would
							// be rejected as UnmappedNotification.
							match crate::Vine::Client::SendRequest::Fn(
								"cocoon-main",

								"$activateByEvent".to_string(),

								json!({ "activationEvent": Event.clone() }),

								30_000,
							)
							.await
							{
								Ok(_) => DeliveredEvents.push(Event),

								Err(Error) => {
									dev_log!(
										"extensions",

										"warn: extensions:activate {} fallback \
										 $activateByEvent({}) failed: {}",
										ExtensionID,

										Event,

										Error
									);
								},
							}
						}

						if !DeliveredEvents.is_empty() && !SynthesizedWildcard {
							let FirstEvent = DeliveredEvents
								.first()
								.cloned()
								.unwrap_or_else(|| "*".to_string());

							let Registry = &RunTime
								.Environment
								.ApplicationState
								.Feature
								.MainThread
								.Services
								.Extensions;

							if !Registry.Contains(&ExtensionID) {
								Registry.Insert(
									ExtensionID.clone(),

									json!({
										"extensionId": ExtensionID.clone(),
										"state": "registered",
									}),
								);
							}

							Registry.UpdateEntry(&ExtensionID, |Extension| {
								Extension.insert(
									"active".to_string(),

									json!(false),
								);

								Extension.insert(
									"state".to_string(),

									json!("activating"),
								);

								Extension.insert(
									"reason".to_string(),

									json!({
										"startup": false,
										"extensionId": {
											"value": ExtensionID.clone(),
										},
										"activationEvent": FirstEvent,
									}),
								);

								Extension.insert(
									"fallbackActivationEvents".to_string(),

									json!(DeliveredEvents),
								);

								Extension.remove("error");

								Extension.remove("failedAt");

								Extension.remove("missingExtensionDependency");
							});
						}
					} else {
						dev_log!(
							"extensions",

							"extensions:activate {} -> $activate ok",

							ExtensionID
						);
					}

					Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
				}
			},

			// `ExtensionManagementChannelClient.getInstalled` →
			// `extensions:getInstalled`. `ExtensionsGetInstalled` builds the
			// `ILocalExtension[]` wrapper; `ExtensionsGetAll` returns raw
			// manifests. Do NOT alias - payload shapes differ.
			Store::Vocabulary::IPC::Extensions_Get_Installed | Store::Vocabulary::IPC::Extensions_Scan_System_Extensions => {
				// Log a bounded preview of every argument; `Arguments[0]` is the
				// type filter.
				let ArgsSummary = Arguments
					.iter()
					.enumerate()
					.map(|(Index, V)| {
						let Preview = M!(serde_json::to_string(V) |> Default);

						let Trimmed = if Preview.len() > 180 {
							let CutAt = Preview
								.char_indices()
								.map(|(Index, _)| Index)
								.take_while(|Index| *Index <= 180)
								.last()
								.unwrap_or(0);

							format!("{}...", &Preview[..CutAt])
						} else {
							Preview
						};

						format!("[{}]={}", Index, Trimmed)
					})
					.collect::<Vec<_>>()
					.join(" ");

				dev_log!("extensions", "{} Arguments={}", command, ArgsSummary);

				// `scanSystemExtensions` →
				// `getInstalled(type=ExtensionType.System)`.
				let EffectiveArgs =
					if *command == *Store::Vocabulary::IPC::Extensions_Scan_System_Extensions {
						let mut Overridden = Arguments.clone();

						if Overridden.is_empty() {
							Overridden.push(Value::Null);
						}

						Overridden[0] = json!(0);

						Overridden
					} else {
						Arguments.clone()
					};

				Some(
					ExtensionsGetInstalled(RunTime.clone(), EffectiveArgs)
						.await
						.map(Overlay_Metadata),
				)
			},

			Store::Vocabulary::IPC::Extensions_Scan_User_Extensions => {
				dev_log!(
					"extensions",

					"{} (forwarded to getInstalled with type=User)",

					command
				);

				let mut UserArgs = Arguments.clone();

				if UserArgs.is_empty() {
					UserArgs.push(Value::Null);
				}

				UserArgs[0] = json!(1);

				Some(
					ExtensionsGetInstalled(RunTime.clone(), UserArgs)
						.await
						.map(Overlay_Metadata),
				)
			},

			Store::Vocabulary::IPC::Extensions_Get_Uninstalled => {
				dev_log!("extensions", "{} (refused: no cross-profile registry)", command);

				Some(Err(String::from(
					"extensions:getUninstalled is not supported by this host: no cross-profile extension registry is modelled",
				)))
			},

			// Gallery queries: one registry entry per named identifier.
			Store::Vocabulary::IPC::Extensions_Query
			| Store::Vocabulary::IPC::Extensions_Get_Extensions => {
				let IDs = IDs_From_Args(&Arguments);

				let TargetPlatform = Arguments
					.get(1)
					.and_then(Value::as_object)
					.and_then(|Options| Options.get("targetPlatform"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Options =
					crate::ExtensionManagement::Gallery::Query_Options::From_Args(
						&Arguments,
					);

				let RequestedVersion = Arguments
					.get(1)
					.and_then(Value::as_object)
					.and_then(|Options| Options.get("version"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				dev_log!(
					"extensions",

					"{} querying {} identifier(s) (targetPlatform={})",

					command,

					IDs.len(),

					match TargetPlatform.is_empty() {
						true => "host",

						false => TargetPlatform.as_str(),
					}
				);

				let Outcome = match IDs.len() > 1 {
					true => {
						crate::ExtensionManagement::Gallery::Query_Latest_Options(
							&IDs,

							&TargetPlatform,

							&Options,
						)
						.await
					},

					false => {
						crate::ExtensionManagement::Gallery::Query_With_Options(
							&IDs,

							&RequestedVersion,

							&TargetPlatform,

							&Options,
						)
						.await
					},
				};

				match Outcome {
					Ok(Entries) => Some(Ok(Value::Array(Entries))),

					Err(Why) => Some(Err(Why)),
				}
			},

			// The registry publishes no recommendation feed; refuse explicitly
			// instead of answering an empty list that looks like "no
			// recommendations".
			Store::Vocabulary::IPC::Extensions_Get_Recommendations => {
				dev_log!(
					"extensions",

					"{} (refused: no registry recommendation feed)",

					command
				);

				Some(Err(String::from(
					"extensions:getRecommendations is not supported by this host: no registry recommendation feed",
				)))
			},

			Store::Vocabulary::IPC::Extensions_Search => {
				let (
					Query,

					Size,

					Offset,

					SortBy,

					SortOrder,

					Category,

					TargetPlatform,
				) = Search_Arguments(&Arguments);

				let Options =
					crate::ExtensionManagement::Gallery::Query_Options::From_Args(
						&Arguments,
					);

				dev_log!(
					"extensions",

					"extensions:search query='{}' size={} offset={} \
					 sortBy='{}' sortOrder='{}' category='{}' \
					 targetPlatform='{}'",

					Query,

					Size,

					Offset,

					SortBy,

					SortOrder,

					Category,

					TargetPlatform
				);

				match crate::ExtensionManagement::Gallery::Search_With_Options(
					&Query,

					Offset,

					Size,

					&SortBy,

					&SortOrder,

					&Category,

					&TargetPlatform,

					&Options,
				)
				.await
				{
					Ok(Result) => Some(Ok(Result)),

					Err(Why) => Some(Err(Why)),
				}
			},

			Store::Vocabulary::IPC::Extensions_Get_Core_Translation => {
				dev_log!(
					"extensions",

					"{} (refused: translation assets are read by the gallery substitute)",

					command
				);

				Some(Err(String::from(
					"extensions:getCoreTranslation is not supported by this host: language-pack translation assets are resolved by the gallery substitute",
				)))
			},

			// The workbench bridge forwards every write to VS Code's
			// disabled-extension list here so Mountain can keep the extension
			// host in step with the UI.
			Store::Vocabulary::IPC::Extensions_Set_Disabled => {
				let IDs = crate::ExtensionManagement::Enablement::Parse(
					Arguments.first().unwrap_or(&Value::Null),
				);

				// Optional second argument: the workbench storage scope
				// (`StorageScope.WORKSPACE = 1`) or its name. The Rest bridge
				// forwards `[value, scope]`, so a workspace-scoped write targets
				// the workspace memento instead of overwriting the global list.
				let Workspace = Scope_Is_Workspace(Arguments.get(1));

				dev_log!(
					"extensions",

					"extensions:setDisabled count={} workspace={}",

					IDs.len(),

					Workspace
				);

				crate::ExtensionManagement::Enablement::SetDisabledScoped(
					&RunTime.Environment,

					&IDs,

					Workspace,
				)
				.await;

				crate::ExtensionManagement::Enablement::Sync(&RunTime.Environment);

				Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
			},

			// Mirror write for VS Code's `extensionsIdentifiers/enabled`
			// override list. The workbench writes a workspace re-enable here;
			// Mountain subtracts the stored ids from the effective disabled set
			// and pushes the delta to Cocoon.
			"extensions:setEnabled" | "extensions:updateEnabled" => {
				let IDs = crate::ExtensionManagement::Enablement::Parse(
					Arguments.first().unwrap_or(&Value::Null),
				);

				let Workspace = Scope_Is_Workspace(Arguments.get(1));

				dev_log!(
					"extensions",

					"extensions:setEnabled count={} workspace={}",

					IDs.len(),

					Workspace
				);

				crate::ExtensionManagement::Enablement::SetEnabledScoped(
					&RunTime.Environment,

					&IDs,

					Workspace,
				)
				.await;

				crate::ExtensionManagement::Enablement::Sync(&RunTime.Environment);

				Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
			},

			Store::Vocabulary::IPC::Extensions_Download => {
				let Identifier = Arguments
					.first()
					.and_then(Id_From_Value)
					.unwrap_or_default();

				if Identifier.is_empty() {
					return Some(Err(String::from(
						"extensions:download requires an extension identifier",
					)));
				}

				let Version = Version_From_Args(&Arguments);

				let TargetPlatform = Arguments
					.first()
					.and_then(|Each| {
						Each.get("properties")
							.and_then(|Properties| {
								Properties.get("targetPlatform")
							})
							.or_else(|| Each.get("targetPlatform"))
					})
					.and_then(Value::as_str)
					.or_else(|| {
						Arguments.get(2).and_then(Value::as_str)
					})
					.unwrap_or("")
					.to_string();

				let Options =
					crate::ExtensionManagement::Gallery::Query_Options::From_Args(
						&Arguments,
					);

				dev_log!(
					"extensions",

					"extensions:download {} @ {} (targetPlatform={})",

					Identifier,

					match Version.is_empty() {
						true => "latest",

						false => Version.as_str(),
					},

					match TargetPlatform.is_empty() {
						true => "host",

						false => TargetPlatform.as_str(),
					},
				);

				match crate::ExtensionManagement::Gallery::Download_With_Options(
					&Identifier,

					&Version,

					&TargetPlatform,

					&Options,
				)
				.await
				{
					Ok(URI) => Some(Ok(URI)),

					Err(Why) => Some(Err(Why)),
				}
			},

			Store::Vocabulary::IPC::Extensions_Get_Extensions_Control_Manifest => {
				dev_log!("extensions", "{} (control manifest)", command);

				Some(Ok(
					crate::ExtensionManagement::Gallery::ControlManifest(),
				))
			},

			Store::Vocabulary::IPC::Extensions_Reset_Pinned_State_For_All_User_Extensions => {
				let Pinned = Arguments
					.first()
					.and_then(Value::as_bool)
					.unwrap_or(false);

				let mut Fields = serde_json::Map::new();

				Fields.insert("pinned".to_string(), Value::Bool(Pinned));

				let Scanned = &RunTime
					.Environment
					.ApplicationState
					.Extension
					.ScannedExtensions;

				let mut Updated = 0usize;

				for (Key, Description) in Scanned.GetAll() {
					if Description.IsBuiltin {
						continue;
					}

					let ID = Description
						.Identifier
						.get("value")
						.and_then(Value::as_str)
						.filter(|Each| !Each.is_empty())
						.map(str::to_string)
						.unwrap_or(Key);

					let _ = ExtensionMetadata::Merge(&ID.to_lowercase(), &Fields);

					let _ = crate::ExtensionManagement::Enablement::Metadata::Merge(
						&ID.to_lowercase(),

						&Fields,
					);

					Updated += 1;
				}

				crate::IPC::WindServiceHandlers::Extensions::ExtensionsGetInstalled::BumpScanGeneration();

				dev_log!(
					"extensions",

					"{} set pinned={} on {} user extension(s)",

					command,

					Pinned,

					Updated
				);

				Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
			},

			// Local VSIX install.
			Store::Vocabulary::IPC::Extensions_Install => {
				Some(
					ExtensionInstall::Fn(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			Store::Vocabulary::IPC::Extensions_Uninstall => {
				Some(
					ExtensionUninstall::Fn(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			// Reads `extension/package.json` from a `.vsix` archive.
			Store::Vocabulary::IPC::Extensions_Get_Manifest => {
				Some(ExtensionGetManifest::Fn(Arguments).await)
			},

			// `extensions:reinstall`: fetch the latest VSIX from the gallery
			// and install it through the same local-VSIX path.
			Store::Vocabulary::IPC::Extensions_Reinstall => {
				let ExtID = ArgString(&Arguments, 0);

				if ExtID.is_empty() {
					return Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")));
				}

				dev_log!(
					"extensions",

					"extensions:reinstall {} via gallery",

					ExtID
				);

				match crate::ExtensionManagement::Gallery::Download(&ExtID, "").await {
					Ok(URI) => {
						Some(
							ExtensionInstall::Fn(
								ApplicationHandle.clone(),

								RunTime.clone(),

								vec![URI],
							)
							.await,
						)
					},

					Err(Why) => Some(Err(Why)),
				}
			},

			// `extensions:updateMetadata(local, metadata, profileLocation)`
			// asks the host to store `ILocalExtension` metadata (pinned,
			// preRelease, publisherId, uuid, ...) and answer the updated
			// extension. `Arguments[0]` is the local envelope (or its id) and
			// `Arguments[1]` the metadata object; merge it into the
			// process-local metadata store and answer the envelope overlaid
			// with the stored metadata. Only malformed arguments refuse.
			Store::Vocabulary::IPC::Extensions_Update_Metadata => {
				let LocalID = Arguments
					.first()
					.and_then(Id_From_Value)
					.unwrap_or_default();

				let Metadata = Arguments
					.get(1)
					.and_then(Value::as_object)
					.or_else(|| {
						Arguments
							.first()
							.and_then(|Local| Local.get("metadata"))
							.and_then(Value::as_object)
					})
					.cloned();

				let Some(mut Metadata) = Metadata else {
					dev_log!(
						"extensions",

						"{} refused: metadata argument is not an object (id={})",

						command,

						LocalID
					);

					return Some(Err(format!(
						"extensions:updateMetadata: expected a metadata object in \
						 argument 1 (id={LocalID})"
					)));
				};

				if LocalID.is_empty() {
					dev_log!(
						"extensions",

						"{} refused: missing extension identifier",

						command
					);

					return Some(Err(
						"extensions:updateMetadata: missing extension identifier \
						 in argument 0"
							.to_string(),
					));
				}

				// `Arguments[2]` is the profile location the metadata belongs
				// to. The metadata store is keyed by extension id only, so the
				// location is retained on the entry for callers that need the
				// per-profile association.
				if !Metadata.contains_key("profileLocation") {
					if let Some(Profile) =
						Arguments.get(2).filter(|Each| !Each.is_null())

					{
						Metadata.insert(
							"profileLocation".to_string(),

							Profile.clone(),
						);
					}
				}

				let Merged = ExtensionMetadata::Merge(
					&LocalID.to_lowercase(),

					&Metadata,
				);

				// Persist the same fields so pinned/preRelease/scopes survive a
				// host restart and a rescan. A third argument (or an embedded
				// `profileLocation`) additionally stores a profile-scoped copy
				// keyed `<id>@<location>` beside the base entry, so a later
				// overlay for that profile selects the profile's flags.
				let ProfileLocation = Arguments
					.get(2)
					.filter(|Each| !Each.is_null())
					.or_else(|| Metadata.get("profileLocation"))
					.map(|Each| match Each {
						Value::String(Text) => Text.clone(),

						Other => Other.to_string(),
					});

				let _ = crate::ExtensionManagement::Enablement::Metadata::Merge_Profile(
					&LocalID.to_lowercase(),

					&Metadata,

					ProfileLocation.as_deref(),
				);

				crate::IPC::WindServiceHandlers::Extensions::ExtensionsGetInstalled::BumpScanGeneration();

				dev_log!(
					"extensions",

					"{} stored {} metadata field(s) for {}",

					command,

					Metadata.len(),

					LocalID
				);

				// Answer the local envelope the caller sent, overlaid with the
				// complete stored metadata; a bare id answers with the merged
				// object.
				let Answer = match Arguments.first() {
					Some(Value::Object(Local)) => {
						let mut Updated = Local.clone();

						if let Value::Object(Stored) = &Merged {
							for (Key, Each) in Stored {
								Updated.insert(Key.clone(), Each.clone());
							}
						}

						Value::Object(Updated)
					},

					_ => Merged,
				};

				Some(Ok(Answer))
			},

			// Extension-management channels the workbench's channel client
			// calls that are not in the channel registry: platform, gallery
			// installs, zip, scope toggle and cache cleanup.
			"extensions:getTargetPlatform" => Some(Ok(json!(Platform_Target()))),

			"extensions:installFromGallery" => {
				let Extension = Arguments.first().cloned().unwrap_or(Value::Null);

				dev_log!(
					"extensions",

					"extensions:installFromGallery {}",

					Id_From_Value(&Extension).unwrap_or_default()
				);

				match Install_From_Gallery(&Extension, &ApplicationHandle, &RunTime).await {
					Ok(Local) => Some(Ok(Local)),

					Err(Why) => Some(Err(Why)),
				}
			},

			"extensions:installGalleryExtensions" => {
				let Items:Vec<Value> = Arguments
					.first()
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Results:Vec<Value> = Vec::new();

				for Item in Items {
					let Extension = Item
						.get("extension")
						.cloned()
						.unwrap_or_else(|| Item.clone());

					let Identifier = Id_From_Value(&Extension).unwrap_or_default();

					let Options =
						Item.get("options").cloned().unwrap_or(Value::Null);

					let ProfileLocation = Options
						.get("profileLocation")
						.cloned()
						.unwrap_or(Value::Null);

					match Install_From_Gallery(&Extension, &ApplicationHandle, &RunTime).await {
						Ok(Local) => Results.push(json!({
							"identifier": { "id": Identifier },
							"operation": 2,
							"profileLocation": ProfileLocation,
							"source": Extension,
							"local": Local,
						})),

						Err(Why) => Results.push(json!({
							"identifier": { "id": Identifier },
							"operation": 2,
							"profileLocation": ProfileLocation,
							"source": Extension,
							"error": Why,
						})),
					}
				}

				Some(Ok(Value::Array(Results)))
			},

			"extensions:uninstallExtensions" => {
				let Items:Vec<Value> = Arguments
					.first()
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Failed:Option<String> = None;

				for Item in Items {
					let Extension = Item
						.get("extension")
						.cloned()
						.unwrap_or_else(|| Item.clone());

					if let Some(Identifier) = Id_From_Value(&Extension) {
						if let Err(Why) = ExtensionUninstall::Fn(
							ApplicationHandle.clone(),

							RunTime.clone(),

							vec![json!(Identifier)],
						)
						.await
						{
							Failed = Some(Why);
						}
					}
				}

				match Failed {
					Some(Why) => Some(Err(Why)),

					None => Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter"))),
				}
			},

			// Toggle `isApplicationScoped` on the local envelope and remember it
			// in the metadata store so the next `getInstalled` overlays it.
			// Built-ins and language packs are always application-scoped and
			// are returned unchanged.
			"extensions:toggleApplicationScope" => {
				let Local = Arguments.first().cloned().unwrap_or(Value::Null);

				match Local {
					Value::Object(mut Fields) => {
						let IsBuiltin = Fields
							.get("isBuiltin")
							.and_then(Value::as_bool)
							.unwrap_or(false);

						let IsLanguagePack = Fields
							.get("manifest")
							.and_then(|Manifest| Manifest.get("contributes"))
							.and_then(|Contributes| {
								Contributes.get("localizations")
							})
							.and_then(Value::as_array)
							.is_some_and(|Localizations| {
								!Localizations.is_empty()
							});

						if IsBuiltin || IsLanguagePack {
							return Some(Ok(Value::Object(Fields)));
						}

						let Current = Fields
							.get("isApplicationScoped")
							.and_then(Value::as_bool)
							.unwrap_or(false);

						let Toggled = !Current;

						Fields.insert(
							"isApplicationScoped".to_string(),

							Value::Bool(Toggled),
						);

						let Updated = Value::Object(Fields);

						if let Some(ID) = Id_From_Value(&Updated) {
							let mut Metadata = serde_json::Map::new();

							Metadata.insert(
								"isApplicationScoped".to_string(),

								Value::Bool(Toggled),
							);

							let _ = ExtensionMetadata::Merge(
								&ID.to_lowercase(),

								&Metadata,
							);

							let _ = crate::ExtensionManagement::Enablement::Metadata::Merge(
								&ID.to_lowercase(),

								&Metadata,
							);

							crate::IPC::WindServiceHandlers::Extensions::ExtensionsGetInstalled::BumpScanGeneration();
						}

						dev_log!(
							"extensions",

							"{} toggled isApplicationScoped={} for {}",

							command,

							Toggled,

							Id_From_Value(&Updated).unwrap_or_default()
						);

						Some(Ok(Updated))
					},

					Other => Some(Ok(Other)),
				}
			},

			// Copies extension directories from one profile location to another
			// (the workbench's `copyExtensions(fromProfileLocation,
			// toProfileLocation)`): every source extension directory not yet
			// present in the target is copied recursively.
			"extensions:copyExtensions" => {
				let From = Arguments.first().and_then(|Each| PathExtraction::Fn(Each).ok());

				let To = Arguments.get(1).and_then(|Each| PathExtraction::Fn(Each).ok());

				match (From, To) {
					(Some(From), Some(To))

						if From != To && std::path::Path::new(&From).is_dir() =>
					{
						let TargetRoot = std::path::Path::new(&To);

						let mut Copied = 0usize;

						let mut Failure: Option<String> = None;

						if let Ok(Entries) = std::fs::read_dir(&From) {
							for Entry in Entries.flatten() {
								let Source = Entry.path();

								if !Source.is_dir() {
									continue;
								}

								let Target = TargetRoot.join(Entry.file_name());

								if Target.exists() {
									continue;
								}

								match Copy_Directory(&Source, &Target) {
									Ok(()) => Copied += 1,

									Err(Why) => {
										Failure = Some(Why);

										break;
									},
								}
							}
						}

						match Failure {
							Some(Why) => Some(Err(Why)),

							None => {
								dev_log!(
									"extensions",

									"extensions:copyExtensions copied {} extension(s) into {}",

									Copied,

									To
								);

								Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
							},
						}
					},

					_ => Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter"))),
				}
			},

			"extensions:cleanUp" => {
				let Directory =
					crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
						.join("cache")
						.join("extensions");

				let mut Removed = 0usize;

				if let Ok(Entries) = std::fs::read_dir(&Directory) {
					for Entry in Entries.flatten() {
						let Path = Entry.path();

						if Path.is_file() && std::fs::remove_file(&Path).is_ok() {
							Removed += 1;
						}
					}
				}

				dev_log!(
					"extensions",

					"extensions:cleanUp removed {} cached file(s)",

					Removed
				);

				Some(Store::Discard::Ack(Store::Discard::Reason::New("Extensions:ExtensionsRouter")))
			},

			"extensions:zip" => {
				let Extension = Arguments.first().cloned().unwrap_or(Value::Null);

				Some(crate::IPC::WindServiceHandlers::Extension::ExtensionZIP::Fn(&Extension))
			},

			// No tips provider: refuse explicitly rather than answering an
			// empty list.
			"extensions:getConfigBasedTips"
			| "extensions:getImportantExecutableBasedTips"
			| "extensions:getOtherExecutableBasedTips" => {
				dev_log!(
					"extensions",

					"{} (refused: no tips provider)",

					command
				);

				Some(Err(format!(
					"{command} is not supported by this host: no extension tips provider"
				)))
			},

			// Copy the requested extensions from one profile's extension
			// directory into another (the workbench's
			// `installExtensionsFromProfile(extensions, from, to)`): every
			// matching source directory not yet present in the target is copied
			// recursively and answered as an `ILocalExtension` envelope.
			"extensions:installExtensionsFromProfile" => {
				let Requested = match Arguments.first() {
					Some(_) => IDs_From_Args(&Arguments[..1]),

					None => Vec::new(),
				};

				let From = Arguments
					.get(1)
					.and_then(|Each| PathExtraction::Fn(Each).ok());

				let To = Arguments
					.get(2)
					.and_then(|Each| PathExtraction::Fn(Each).ok());

				match (From, To) {
					(Some(From), Some(To))

						if From != To && std::path::Path::new(&From).is_dir() =>
					{
						let TargetRoot = std::path::Path::new(&To);

						let mut Installed:Vec<Value> = Vec::new();

						let mut Failure:Option<String> = None;

						if let Ok(Entries) = std::fs::read_dir(&From) {
							for Entry in Entries.flatten() {
								let Source = Entry.path();

								if !Source.is_dir() {
									continue;
								}

								let Ok(Text) = std::fs::read_to_string(
									Source.join("package.json"),
								) else {
									continue;
								};

								let Ok(Manifest) =
									serde_json::from_str::<Value>(&Text)

								else {
									continue;
								};

								let Publisher = Manifest
									.get("publisher")
									.and_then(Value::as_str)
									.unwrap_or("unknown");

								let Name = Manifest
									.get("name")
									.and_then(Value::as_str)
									.unwrap_or("unknown");

								let ID = format!("{}.{}", Publisher, Name);

								if !Requested.is_empty()

									&& !Requested.iter().any(|Each| {
										Each.eq_ignore_ascii_case(&ID)
									})

								{
									continue;
								}

								let Target = TargetRoot.join(Entry.file_name());

								if !Target.exists() {
									if let Err(Why) =
										Copy_Directory(&Source, &Target)

									{
										Failure = Some(Why);

										break;
									}
								}

								Installed.push(Local_Envelope(
									&ID, &Source, Manifest,
								));
							}
						}

						match Failure {
							Some(Why) => Some(Err(Why)),

							None => {
								dev_log!(
									"extensions",

									"extensions:installExtensionsFromProfile \
									 copied/kept {} extension(s) into {}",
									Installed.len(),

									To
								);

								Some(Ok(Value::Array(Installed)))
							},
						}
					},

					_ => Some(Ok(Value::Array(Vec::new()))),
				}
			},

			// Install an unpacked extension directory: package it as a `.vsix`
			// (entries under `extension/`) and install it through the local
			// VSIX path.
			"extensions:installFromLocation" => {
				// `PathExtraction::Fn` decodes a `file://` URI, a Windows
				// `/C:/...` URI path and a `{ path }` object to a native path.
				let Location = Arguments
					.first()
					.and_then(|Each| PathExtraction::Fn(Each).ok());

				let Location = match Location {
					Some(Location) => Location,

					None => {
						return Some(Err(String::from(
							"extensions:installFromLocation requires a location",
						)));
					},
				};

				let Source = std::path::PathBuf::from(Location);

				match crate::IPC::WindServiceHandlers::Extension::ExtensionZIP::Directory_To_VSIX(&Source) {
					Ok(URI) => {
						Some(
							ExtensionInstall::Fn(
								ApplicationHandle.clone(),

								RunTime.clone(),

								vec![URI],
							)
							.await,
						)
					},

					Err(Why) => Some(Err(Why)),
				}
			},
		},

		Fallback: None,
	}
}

/// Proves the search-argument helpers keep the workbench's positional shape,
/// extract `category:` filters and recognise a platform-only trailing slot.
#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	/// A `category:` term moves out of the free-text query.
	#[test]
	fn extracts_category_filter_from_search_text() {
		let (Query, Category) = Extract_Category("category:themes git");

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
}
