//! # WindowDialogs::Dialog::ShowOpenDialog: ask for files to open
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   builds an `OpenDialog` from the options carried by `Params` and asks
//!   `Environment.ShowOpenDialog`; returns the chosen paths as `URIComponents`
//!   objects or `null` when cancelled, matching
//!   `MainThreadDiaglogsShape.$showOpenDialog`'s `URIComponents[] | undefined`
//!   contract (the ext host maps a falsy reply to `undefined` and revives each
//!   component with `URI.revive`).
//! - `MUST` forward every ext-host `OpenDialogOptions` field: `title`,
//!   `defaultUri`/`defaultPath` (to `Base.DefaultPath`), `filters` (map or
//!   array; to `Base.FilterList`), `canSelectFiles`, `canSelectFolders`,
//!   `canSelectMany` and `openLabel` (mechanism: `Options_Of` +
//!   `DefaultPath_Of`/`Filters_Of`/`Flag_Of`/`Text_Of`).
//! - `MUST` map Electron-style `properties` (`openDirectory` ->
//!   `CanSelectFolders: true`, `CanSelectFiles: false`; `multiSelections` ->
//!   `CanSelectMany: true`) when the explicit `canSelect*` flags are absent,
//!   and forward the raw list in `OpenDialog::DTOOpenDialog::Properties`.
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
//! - URI components are built with `file::Fn`, so Windows drive paths become `{
//!   scheme: "file", path: "/C:/..." }`.

/// Returns the options object carried by `<Params>`.
pub(crate) mod Options_Of;

/// Reads a non-empty string field from `<Options>` (unwrapping `{ "value": ...
/// }`).
pub(crate) mod Text_Of;

/// Reads a boolean field from `<Options>`.
pub(crate) mod Flag_Of;

/// Converts the ext-host `defaultUri`/DTO `defaultPath` into a path string.
pub(crate) mod DefaultPath_Of;

/// Normalizes the ext-host `filters` map/array and the DTO `filterList` into
/// `FileFilter` entries.
pub(crate) mod Filters_Of;

/// Reads the Electron-style `properties` string list from `<Options>`.
mod Properties_Of;

/// Show the open dialog and return the chosen URIs.
pub async fn Fn(
	RequestID: u64,

	Params: Value,

	Environment: &MountainEnvironment,
) -> Response<GenericResponse> {
	let Options = Options_Of::Fn(&Params);

	let Properties = Properties_Of::Fn(Options);

	let HasOpenDirectory =
		Properties.iter().any(|Each| Each.as_str() == "openDirectory");

	let HasMultiSelections =
		Properties.iter().any(|Each| Each.as_str() == "multiSelections");

	let CanSelectFolders =
		Flag_Of::Fn(Options, "canSelectFolders").or_else(|| {
			match HasOpenDirectory {
				true => Some(true),

				false => None,
			}
		});

	let CanSelectFiles = Flag_Of::Fn(Options, "canSelectFiles").or_else(|| {
		match HasOpenDirectory {
			true => Some(false),

			false => None,
		}
	});

	let CanSelectMany = Flag_Of::Fn(Options, "canSelectMany").or_else(|| {
		match HasMultiSelections {
			true => Some(true),

			false => None,
		}
	});

	match Environment
		.ShowOpenDialog(Some(OpenDialog::DTOOpenDialog {
			Base: Dialog::DTODialog {
				Title: Text_Of::Fn(Options, "title"),

				DefaultPath: DefaultPath_Of::Fn(Options),

				FilterList: Filters_Of::Fn(Options),
			},

			CanSelectMany,

			CanSelectFolders,

			CanSelectFiles,

			OpenLabel: Text_Of::Fn(Options, "openLabel"),

			Properties: match Properties.is_empty() {
				true => None,

				false => Some(Properties),
			},
		}))
		.await
	{
		Ok(Some(Paths)) => {
			let URIs: Vec<Value> = Paths
				.iter()
				.map(|P| {
					crate::VSCode::base::common::uri::URI::file::Fn(
						P.to_string_lossy().as_ref(),
					)
				})
				.collect();

			super::super::super::FileSystem::Ok::Fn(RequestID, &json!(URIs))
		},

		Ok(None) => {
			super::super::super::FileSystem::Ok::Fn(RequestID, &Value::Null)
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{
	DTO::{Dialog, OpenDialog},
	Provider,
	Provider::UserInterfaceProviderTrait as _,
};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
