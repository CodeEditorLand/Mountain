//! # WindowDialogs::ShowOpenDialog: ask for files to open
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   builds an `OpenDialog` from the options carried by `Params` and asks
//!   `Environment.ShowOpenDialog`; returns the chosen paths as
//!   `UriComponents` objects or `null` when cancelled, matching
//!   `MainThreadDiaglogsShape.$showOpenDialog`'s `UriComponents[] |
//!   undefined` contract (the ext host maps a falsy reply to `undefined` and
//!   revives each component with `URI.revive`).
//! - `MUST` forward every ext-host `OpenDialogOptions` field: `title`,
//!   `defaultUri`/`defaultPath` (to `Base.DefaultPath`), `filters` (map or
//!   array; to `Base.FilterList`), `canSelectFiles`, `canSelectFolders`,
//!   `canSelectMany` and `openLabel` (mechanism: `Options_Of` +
//!   `DefaultPath_Of`/`Filters_Of`/`Flag_Of`/`Text_Of`).
//! - `MUST` map Electron-style `properties` (`openDirectory` ->
//!   `CanSelectFolders: true`, `CanSelectFiles: false`; `multiSelections` ->
//!   `CanSelectMany: true`) when the explicit `canSelect*` flags are absent,
//!   and forward the raw list in `OpenDialog::Struct::Properties`.
//! - State machine: `Requested` -> `OptionsMapped` -> `Shown` ->
//!   `Selected`/`Cancelled`; a cancelled dialog answers `null` (mechanism:
//!   `match` on the provider's `Ok(None)`).
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing or empty text field leaves its DTO field `None` (mechanism:
//!   `Text_Of`).
//! - Filter entries with no string extensions are dropped; an unknown filter
//!   name defaults to `"Files"`.
//! - A `defaultUri` with a non-`file` scheme is rendered as `scheme:path`; the
//!   provider owns any rejection.
//! - URI components are built with `FromFilePath::Fn`, so Windows drive paths
//!   become `{ scheme: "file", path: "/C:/..." }`.

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{
	DTO::{Dialog, FileFilter, OpenDialog},
	Provider,
	Provider::Trait as _,
};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Returns the options object carried by `<Params>`.
///
/// Accepts Cocoon's positional shape `[options]`, the legacy wrapper
/// `{ "options": {...} }` and a bare options object.
pub(crate) fn Options_Of(Params:&Value) -> &Value {
	match Params {
		Value::Array(Items) => Items
			.first()
			.filter(|Each| Each.is_object())
			.unwrap_or(&Value::Null),

		Value::Object(Map) => Map
			.get("options")
			.filter(|Each| Each.is_object())
			.unwrap_or(Params),

		_ => &Value::Null,
	}
}

/// Reads a non-empty string field from `<Options>` (unwrapping `{ "value": ... }`).
pub(crate) fn Text_Of(Options:&Value, Key:&str) -> Option<String> {
	Options
		.get(Key)
		.and_then(|Each| Each.get("value").or(Some(Each)))
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string)
}

/// Reads a boolean field from `<Options>`.
pub(crate) fn Flag_Of(Options:&Value, Key:&str) -> Option<bool> {
	Options.get(Key).and_then(Value::as_bool)
}

/// Converts the ext-host `defaultUri`/DTO `defaultPath` into a path string.
pub(crate) fn DefaultPath_Of(Options:&Value) -> Option<String> {
	if let Some(Path) = Options.get("defaultPath").and_then(Value::as_str) {
		if !Path.is_empty() {
			return Some(Path.to_string());
		}
	}

	let Raw = Options
		.get("defaultUri")
		.or_else(|| Options.get("defaultPath"))?;

	if let Some(Text) = Raw.as_str() {
		if Text.is_empty() {
			return None;
		}

		if Text.starts_with("file://") {
			return Some(
				crate::IPC::URIComponents::FromFilePath::ToPath(Text)
					.to_string_lossy()
					.to_string(),
			);
		}

		return Some(Text.to_string());
	}

	let Map = Raw.as_object()?;

	if let Some(FsPath) = Map.get("fsPath").and_then(Value::as_str) {
		if !FsPath.is_empty() {
			return Some(FsPath.to_string());
		}
	}

	let Path = Map.get("path").and_then(Value::as_str)?;

	if Path.is_empty() {
		return None;
	}

	// VS Code `UriComponents.path` for a Windows drive URI is `/c:/...`;
	// native dialogs expect `c:/...`.
	let Normalized = match Path.as_bytes() {
		[b'/', Drive, b':', ..] if Drive.is_ascii_alphabetic() => &Path[1..],

		_ => Path,
	};

	match Map.get("scheme").and_then(Value::as_str) {
		Some("file") | None => Some(Normalized.to_string()),

		Some(Scheme) => Some(format!("{}:{}", Scheme, Normalized)),
	}
}

/// Normalizes the ext-host `filters` map/array and the DTO `filterList` into
/// `FileFilter` entries.
pub(crate) fn Filters_Of(Options:&Value) -> Option<Vec<FileFilter::Struct>> {
	let Raw = Options
		.get("filters")
		.or_else(|| Options.get("filterList"))?;

	let mut Filters:Vec<FileFilter::Struct> = Vec::new();

	match Raw {
		Value::Object(Map) => {
			for (Name, Extensions) in Map {
				let ExtensionList:Vec<String> = Extensions
					.as_array()
					.map(|Entries| {
						Entries
							.iter()
							.filter_map(|Each| {
								Each.as_str().map(str::to_string)
							})
							.collect()
					})
					.unwrap_or_default();

				if !ExtensionList.is_empty() {
					Filters.push(FileFilter::Struct {
						Name:Name.clone(),

						ExtensionList,
					});
				}
			}
		},

		Value::Array(Items) => {
			for Item in Items {
				let Name = Item
					.get("name")
					.or_else(|| Item.get("Name"))
					.and_then(Value::as_str)
					.unwrap_or("Files")
					.to_string();

				let ExtensionList:Vec<String> = Item
					.get("extensions")
					.or_else(|| Item.get("extensionList"))
					.or_else(|| Item.get("Extensions"))
					.or_else(|| Item.get("ExtensionList"))
					.and_then(Value::as_array)
					.map(|Entries| {
						Entries
							.iter()
							.filter_map(|Each| {
								Each.as_str().map(str::to_string)
							})
							.collect()
					})
					.unwrap_or_default();

				if !ExtensionList.is_empty() {
					Filters.push(FileFilter::Struct {
						Name,

						ExtensionList,
					});
				}
			}
		},

		_ => return None,
	}

	match Filters.is_empty() {
		true => None,

		false => Some(Filters),
	}
}

/// Reads the Electron-style `properties` string list from `<Options>`.
fn Properties_Of(Options:&Value) -> Vec<String> {
	Options
		.get("properties")
		.or_else(|| Options.get("Properties"))
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

/// Show the open dialog and return the chosen URIs.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Options = Options_Of(&Params);

	let Properties = Properties_Of(Options);

	let HasOpenDirectory =
		Properties.iter().any(|Each| Each.as_str() == "openDirectory");

	let HasMultiSelections =
		Properties.iter().any(|Each| Each.as_str() == "multiSelections");

	let CanSelectFolders = Flag_Of(Options, "canSelectFolders")
		.or_else(|| match HasOpenDirectory {
			true => Some(true),

			false => None,
		});

	let CanSelectFiles = Flag_Of(Options, "canSelectFiles")
		.or_else(|| match HasOpenDirectory {
			true => Some(false),

			false => None,
		});

	let CanSelectMany = Flag_Of(Options, "canSelectMany")
		.or_else(|| match HasMultiSelections {
			true => Some(true),

			false => None,
		});

	match Environment
		.ShowOpenDialog(Some(OpenDialog::Struct {
			Base:Dialog::Struct {
				Title:Text_Of(Options, "title"),

				DefaultPath:DefaultPath_Of(Options),

				FilterList:Filters_Of(Options),
			},

			CanSelectMany,

			CanSelectFolders,

			CanSelectFiles,

			OpenLabel:Text_Of(Options, "openLabel"),

			Properties:match Properties.is_empty() {
				true => None,

				false => Some(Properties),
			},
		}))
		.await
	{
		Ok(Some(Paths)) => {
			let URIs:Vec<Value> = Paths
				.iter()
				.map(|P| {
					crate::IPC::URIComponents::FromFilePath::Fn(
						P.to_string_lossy().as_ref(),
					)
				})
				.collect();

			super::super::FileSystem::Ok::Fn(RequestID, &json!(URIs))
		},

		Ok(None) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&Value::Null,
			)
		},

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
