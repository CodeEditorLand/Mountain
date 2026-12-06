use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::UserInterface::{
	DTO::Severity,
	UserInterfaceProvider::UserInterfaceProvider,
};
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,

	Severity:MessageSeverity,
) -> Response<GenericResponse> {
	let Message = Params
		.get("message")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Items:Option<Value> = Params
		.get("items")
		.cloned()
		.filter(|V| V.is_array() && !V.as_array().unwrap().is_empty());

	match Environment.ShowMessage(Severity, Message, Items).await {
		Ok(Some(Selected)) => {
			super::super::FileSystem::OkResponse(
				RequestID,
				&json!({ "selectedItem": Selected }),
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
