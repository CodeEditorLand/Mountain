//! # WindowDialogs::ShowOpenDialog: ask for files to open
//!
//! ## What this is
//!
//! Shows the open dialog with the caller's options and returns the chosen URIs.
//!
//! ## What it refuses
//!
//! - A cancel read as a failure: a dismissed dialog returns an empty selection
//!   through a success arm, so cancelling is not an error the extension has to
//!   catch.

use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::UserInterface::{Provider, Provider::Trait as _};
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	use CommonLibrary::UserInterface::DTO::OpenDialog;

	let Title = Params
		.get(0)
		.and_then(|V| V.get("title"))
		.and_then(|T| T.as_str())
		.map(|S| S.to_string());

	let Options = OpenDialog::Struct {
		Base:CommonLibrary::UserInterface::DTO::Dialog::Struct {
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
