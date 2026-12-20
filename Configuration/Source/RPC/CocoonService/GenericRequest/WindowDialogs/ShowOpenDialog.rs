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
//! - URIs are built with `format!("file://{}", path.display())`.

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

	let Title = M!(
		Params
			|> Key(0)
			|> Child("title")
			|> Texted
			|> Map(|S| S.to_string())
	);

	let Options = OpenDialog::Struct {
		Base:Common::UserInterface::DTO::Dialog::Struct {
			Title,
			..Default::default()
		},
		..OpenDialog::Struct::default()
	};

	match Environment.ShowOpenDialog(Some(Options)).await {
		Ok(Some(Paths)) => {
			let Uris:Vec<String> = Paths
				.iter()
				.map(|P| format!("file://{}", P.display()))
				.collect();

			super::super::FileSystem::Ok::Fn(RequestID, &json!(Uris))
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
