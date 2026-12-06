use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::UserInterface::Provider;
use CommonLibrary::UserInterface::Provider::Trait as _;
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
		Base:CommonLibrary::UserInterface::DTO::Dialog { Title, ..Default::default() },
		..SaveDialog::Struct::default()
	};

	match Environment.ShowSaveDialog(Some(Options)).await {
		Ok(Some(Path)) => {
			super::super::FileSystem::OkResponse(
				RequestID,
				&json!(format!("file://{}", Path.display())),
			)
		},

		Ok(None) => {
			super::super::FileSystem::OkResponse(RequestID, &Value::Null)
		},

		Err(Error) => {
			super::super::FileSystem::ErrResponse(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
