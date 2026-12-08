//! # WindowDialogs::ShowSaveDialog: ask where to save
//!
//! ## What this is
//!
//! Shows the save dialog with the caller's options and returns the chosen path.
//!
//! ## What it refuses
//!
//! - A cancel read as a failure: a dismissed dialog returns `null` through a
//!   success arm, so cancelling is not an error the extension has to catch.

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
	use CommonLibrary::UserInterface::DTO::SaveDialog;

	let Title = Params
		.get(0)
		.and_then(|V| V.get("title"))
		.and_then(|T| T.as_str())
		.map(|S| S.to_string());

	let Options = SaveDialog::Struct {
		Base:CommonLibrary::UserInterface::DTO::Dialog::Struct {
			Title,
			..Default::default()
		},
		..SaveDialog::Struct::default()
	};

	match Environment.ShowSaveDialog(Some(Options)).await {
		Ok(Some(Path)) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!(format!("file://{}", Path.display())),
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
