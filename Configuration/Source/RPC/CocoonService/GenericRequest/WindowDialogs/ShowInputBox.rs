//! # WindowDialogs::ShowInputBox: ask for one line of input
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   builds an `InputBox` from the first parameter's `password`, `placeHolder`,
//!   `prompt` and `value` fields, asks `Environment.ShowInputBox`, and returns
//!   the entered text or `null`.
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - `IgnoreFocusOut` and `Title` are always `None`; `IsPassword` is always
//!   `Some(<Flag>)` and defaults to `Some(false)`.
//! - Absent text fields stay `None` rather than becoming `""` (mechanism:
//!   `Texted` + `Map`).
//! - A missing first parameter leaves every text field `None`.

use serde_json::{Value, json};

use tonic::Response;

use Common::UserInterface::{Provider, Provider::Trait as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Show an input box built from the first parameter and return its text.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	use Common::UserInterface::DTO::InputBox;

	match Environment
		.ShowInputBox(Some(InputBox::Struct {
			IgnoreFocusOut:None,

			IsPassword:Some(M!(
				Params
					|> Key(0)
					|> Child("password")
					|> Flagged
					|> Default
			)),

			PlaceHolder:M!(
				Params
					|> Key(0)
					|> Child("placeHolder")
					|> Texted
					|> Map(|S| S.to_string())
			),

			Prompt:M!(
				Params
					|> Key(0)
					|> Child("prompt")
					|> Texted
					|> Map(|S| S.to_string())
			),

			Title:None,

			Value:M!(
				Params
					|> Key(0)
					|> Child("value")
					|> Texted
					|> Map(|S| S.to_string())
			),
		}))
		.await
	{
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
