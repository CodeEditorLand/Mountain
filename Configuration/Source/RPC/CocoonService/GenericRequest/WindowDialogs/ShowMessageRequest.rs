//! # WindowDialogs::ShowMessageRequest: show a message with a severity and commands
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   accepts the MainThread `$showMessage` shape `[severity, message, options,
//!   commands]` and the object shape `{severity, message, options, commands}`,
//!   calls `Environment.ShowMessage` with the decoded severity, message and
//!   optional action list, and returns the selected command handle (positional
//!   shape) or `{ "selectedItem": <Selected> }` (object shape), or `null`.
//! - `MUST` map numeric severity `2` to `Warning` and `3` to `Error`; every
//!   other value is `Info` (mechanism: `match`).
//! - `MUST` map string severities `"warning"`/`"warn"` to `Warning` and
//!   `"error"` to `Error`.
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not validate the command handles or the options object.
//! - A selected title that matches no command title resolves to `null`.
//! - Severity `0` (`Ignore`) is treated as `Info`.

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{DTO::Severity, Provider::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Decode the severity from an object field or positional index.
fn Severity_Of(Params:&Value) -> Severity::Enum {
	match super::super::Parameters::At(Params, "severity", 0) {
		Some(Value::Number(Number)) => {
			match Number.as_i64() {
				Some(2) => Severity::Enum::Warning,

				Some(3) => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		Some(Value::String(Text)) => {
			match Text.as_str() {
				"warning" | "warn" => Severity::Enum::Warning,

				"error" => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		_ => Severity::Enum::Info,
	}
}

/// Show the message with the decoded severity and return the chosen command.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Positional = Params.is_array();

	let Severity = Severity_Of(&Params);

	let Message = super::super::Parameters::Text(&Params, "message", 1);

	let Commands:Vec<Value> = match &Params {
		Value::Array(Items) => {
			Items.get(3).and_then(Value::as_array).cloned().unwrap_or_default()
		},

		Value::Object(Map) => {
			Map.get("commands")
				.or_else(|| Map.get("items"))
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		_ => Vec::new(),
	};

	let Options = match Commands.is_empty() {
		true => None,

		false => Some(json!({ "actions": Commands.clone() })),
	};

	match Environment.ShowMessage(Severity, Message, Options).await {
		Ok(Some(Selected)) => {
			match Positional {
				true => {
					let Handle = Commands
						.iter()
						.find(|Each| {
							Each.get("title").and_then(Value::as_str)
								== Some(Selected.as_str())
						})
						.and_then(|Each| Each.get("handle"))
						.cloned()
						.unwrap_or(Value::Null);

					super::super::FileSystem::Ok::Fn(RequestID, &Handle)
				},

				false => {
					super::super::FileSystem::Ok::Fn(
						RequestID,
						&json!({ "selectedItem": Selected }),
					)
				},
			}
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
