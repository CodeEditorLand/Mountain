//! # WindowDialogs::ShowOpenDialog: ask for files to open
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   builds an `OpenDialog` from the first parameter's `title` and asks
//!   `Environment.ShowOpenDialog`; returns the chosen paths as `file://` URIs
//!   or `[]` when cancelled.
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Only `title` is read from `Params`; every other dialog option stays at its
//!   `Default`.
//! - A missing `title` leaves `Title` as `None` (mechanism: `Texted` + `Map`).
//! - URIs are built with `Url::from_file_path` so Windows drive paths become
//!   `file:///C:/...`.

use serde_json::{Value, json};

use tonic::Response;

use Common::UserInterface::{Provider, Provider::Trait as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Show the open dialog and return the chosen URIs.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	use Common::UserInterface::DTO::OpenDialog;

	match Environment
		.ShowOpenDialog(Some(OpenDialog::Struct {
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
			..OpenDialog::Struct::default()
		}))
		.await
	{
		Ok(Some(Paths)) => {
			let URIs:Vec<String> = Paths
				.iter()
				.map(|P| {
					crate::IPC::URIComponents::FromFilePath::URL(P)
				})
				.collect();

			super::super::FileSystem::Ok::Fn(RequestID, &json!(URIs))
		},

		Ok(None) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,

				&json!(serde_json::Value::Array(vec![])),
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
