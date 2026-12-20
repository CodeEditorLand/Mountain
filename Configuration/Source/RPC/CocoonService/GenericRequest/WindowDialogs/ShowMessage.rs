//! # WindowDialogs::ShowMessage: show a message and return the choice
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>, <Severity>) ->
//!   Response<GenericResponse>`: delegates `message`/`items` extraction to the
//!   `VSCodeAPI/window/showInformationMessage` tile
//!   (`VSCodeAPI::window::showInformationMessage::Resolve(&params_json)`),
//!   forwards the message and optional items to `Environment.ShowMessage` with
//!   `<Severity>`, and returns `{ "selectedItem": <Selected> }` or `null`.
//! - `MUST` treat `items` as absent unless it is a non-empty array (mechanism:
//!   `Filtered`).
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `message` defaults to `""` (tile `Resolve` returns the empty
//!   string for a non-string/absent message).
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

	// The `VSCodeAPI/window/showInformationMessage` tile owns message/items
	// extraction; this arm keeps the caller's severity and the dialog result.
	let Params_JSON =
		serde_json::to_string(&Params).unwrap_or_else(|_| "{}".to_string());

	let Instruction = crate::Tile::Dispatch(
		crate::VSCodeAPI::window::showInformationMessage::SURFACE,

		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Parsed:Value =
		serde_json::from_str(&Instruction).unwrap_or(Value::Null);

	let Message =
		Parsed.get("message").and_then(Value::as_str).unwrap_or("").to_string();

	let Item:Option<Value> = Parsed
		.get("items")
		.cloned()
		.filter(|Value| Value.as_array().is_some_and(|Item| !Item.is_empty()));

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
