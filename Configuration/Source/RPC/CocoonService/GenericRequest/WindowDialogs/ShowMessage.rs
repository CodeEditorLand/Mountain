//! # WindowDialogs::ShowMessage: show a message and return the choice
//!
//! ## What this is
//!
//! Forwards a message, its severity and its optional pick list to the
//! environment, and returns the item the user selected, if any.
//!
//! ## What it refuses
//!
//! - An empty pick list: `items` is filtered to a non-empty array before it is
//!   forwarded, so an empty array is treated as no pick list rather than as a
//!   pick list with nothing in it.

use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::UserInterface::{DTO::Severity, Provider::Trait as _};
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,

	Severity:Severity::Enum,
) -> Response<GenericResponse> {
	let Message = Params
		.get("message")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Items:Option<Value> = Params
		.get("items")
		.cloned()
		.filter(|V| {
			V.as_array().is_some_and(|Items| !Items.is_empty())
		});

	match Environment.ShowMessage(Severity, Message, Items).await {
		Ok(Some(Selected)) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({ "selectedItem": Selected }),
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
