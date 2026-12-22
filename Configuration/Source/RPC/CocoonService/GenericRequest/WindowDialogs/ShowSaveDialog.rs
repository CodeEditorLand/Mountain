//! # WindowDialogs::ShowSaveDialog: ask where to save
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   builds a `SaveDialog` from the first parameter's `title` and asks
//!   `Environment.ShowSaveDialog`; returns the chosen path as a `file://`
//!   URI, or `null` when cancelled.
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Only `title` is read from `Params`; every other dialog option stays at its
//!   `Default`.
//! - A missing `title` leaves `Title` as `None` (mechanism: `Texted` + `Map`).
//! - The reply is a `file://` URI, not a bare path.

use serde_json::{Value, json};

use tonic::Response;

use Common::UserInterface::{Provider, Provider::Trait as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Show the save dialog and return the chosen URI.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	use Common::UserInterface::DTO::SaveDialog;

	match Environment
		.ShowSaveDialog(Some(SaveDialog::Struct {
			Base:Common::UserInterface::DTO::Dialog::Struct {
				Title:M!(
					Params
						|> Key(0)
						|> Child("title")
						|> Texted
						|> Map(|S| S.to_string())
				),
				..Default::default()
			},
			..SaveDialog::Struct::default()
		}))
		.await
	{
		Ok(Some(Path)) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,

				&json!(crate::IPC::URIComponents::FromFilePath::URL(&Path)),
			)
		},

		Ok(None) => super::super::FileSystem::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				Error.to_string(),
			)
		},
	}
}
