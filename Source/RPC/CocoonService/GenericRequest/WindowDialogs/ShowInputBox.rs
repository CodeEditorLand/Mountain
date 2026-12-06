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
	use CommonLibrary::UserInterface::DTO::InputBox;

	let ResolvedOptions = Params.get(0);

	let Options = InputBox::Struct {
		Prompt:ResolvedOptions
			.and_then(|V| V.get("prompt"))
			.and_then(|P| P.as_str())
			.map(|S| S.to_string()),

		PlaceHolder:ResolvedOptions
			.and_then(|V| V.get("placeHolder"))
			.and_then(|P| P.as_str())
			.map(|S| S.to_string()),

		IsPassword:Some(
			ResolvedOptions.and_then(|V| V.get("password"))
				.and_then(|B| B.as_bool())
				.unwrap_or(false),
		),

		Value:ResolvedOptions
			.and_then(|V| V.get("value"))
			.and_then(|V| V.as_str())
			.map(|S| S.to_string()),

		Title:None,

		IgnoreFocusOut:None,
	};

	match Environment.ShowInputBox(Some(Options)).await {
		Ok(Some(Text)) => {
			super::super::FileSystem::OkResponse(RequestID, &json!(Text))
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
