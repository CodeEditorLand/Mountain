//! # WindowDialogs::ShowMessage: show a message and return the choice
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>, <Severity>) ->
//!   Response<GenericResponse>`: forwards `message` and optional `items` to
//!   `Environment.ShowMessage` with `<Severity>`, and returns `{
//!   "selectedItem": <Selected> }` or `null`.
//! - `MUST` treat `items` as absent unless it is a non-empty array (mechanism:
//!   `Filtered`).
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `message` defaults to `""` (mechanism: `Or`).
//! - Severity is chosen by the caller and not read from `Params`.

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{DTO::Severity, Provider::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Forward the message and optional pick list and return the selection.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,

	Severity:Severity::Enum,
) -> Response<GenericResponse> {
	let Message = M!(Params |> Key("message") |> Texted |> Or("") |> Genic);

	let Item:Option<Value> = M!(
		Params
			|> Key("items")
			|> Clone
			|> Filtered(|V| V.as_array().is_some_and(|Item| !Item.is_empty()))
	);

	match Environment.ShowMessage(Severity, Message, Item).await {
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
