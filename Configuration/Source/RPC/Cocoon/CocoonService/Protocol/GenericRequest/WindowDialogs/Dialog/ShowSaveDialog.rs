//! # WindowDialogs::Dialog::ShowSaveDialog: ask where to save
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   builds a `SaveDialog` from the options carried by `Params` and asks
//!   `Environment.ShowSaveDialog`; returns the chosen path as a `UriComponents`
//!   object, or `null` when cancelled (the JSON wire form the ext host maps to
//!   `undefined` and revives with `URI.revive`, matching
//!   `MainThreadDiaglogsShape.$showSaveDialog`'s `UriComponents | undefined`
//!   contract).
//! - `MUST` forward every ext-host `SaveDialogOptions` field: `title`,
//!   `defaultUri`/`defaultPath` (to `Base.DefaultPath`), `filters` (map or
//!   array; to `Base.FilterList`) and `saveLabel` (mechanism: `Options_Of` +
//!   `DefaultPath_Of`/`Filters_Of`/`Text_Of`).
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
//! - The reply is a `UriComponents` object, not a bare path or a `file://`
//!   string.

use serde_json::Value;
use tonic::Response;
use Common::UserInterface::{
	DTO::{Dialog, SaveDialog},
	Provider,
	Provider::Trait as _,
};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use super::ShowOpenDialog::DefaultPath_Of::Fn as DefaultPath_Of;
use super::ShowOpenDialog::Filters_Of::Fn as Filters_Of;
use super::ShowOpenDialog::Options_Of::Fn as Options_Of;
use super::ShowOpenDialog::Text_Of::Fn as Text_Of;

/// Show the save dialog and return the chosen URI.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Options = Options_Of(&Params);

	match Environment
		.ShowSaveDialog(Some(SaveDialog::Struct {
			Base:Dialog::Struct {
				Title:Text_Of(Options, "title"),

				DefaultPath:DefaultPath_Of(Options),

				FilterList:Filters_Of(Options),
			},

			SaveLabel:Text_Of(Options, "saveLabel"),
		}))
		.await
	{
		Ok(Some(Path)) => {
			let URI = crate::VSCode::base::common::uri::URI::file::Fn(
				Path.to_string_lossy().as_ref(),
			);

			super::super::super::FileSystem::Ok::Fn(RequestID, &URI)
		},

		Ok(None) => super::super::super::FileSystem::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
