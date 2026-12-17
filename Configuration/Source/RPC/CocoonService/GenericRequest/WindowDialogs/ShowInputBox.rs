//! # WindowDialogs::ShowInputBox: ask for one line of input
//!
//! ## What this is
//!
//! Builds an `InputBox` from the first parameter - prompt, placeholder and
//! their siblings - and forwards it to the environment.
//!
//! ## What it refuses
//!
//! - A required prompt: every field of the box is optional and absent fields
//!   stay absent, so the dialog is never filled in with a placeholder the
//!   caller did not ask for.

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
	use CommonLibrary::UserInterface::DTO::InputBox;

	let Options = InputBox::Struct {
		Prompt:M!(
			Params
				|> Key(0)
				|> Child("prompt")
				|> Texted
				|> Map(|S| S.to_string())
		),

		PlaceHolder:M!(
			Params
				|> Key(0)
				|> Child("placeHolder")
				|> Texted
				|> Map(|S| S.to_string())
		),

		IsPassword:Some(M!(
			Params
				|> Key(0)
				|> Child("password")
				|> Flagged
				|> Default
		)),

		Value:M!(
			Params
				|> Key(0)
				|> Child("value")
				|> Texted
				|> Map(|S| S.to_string())
		),

		Title:None,

		IgnoreFocusOut:None,
	};

	match Environment.ShowInputBox(Some(Options)).await {
		Ok(Some(Text)) => {
			super::super::FileSystem::Ok::Fn(RequestID, &json!(Text))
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
