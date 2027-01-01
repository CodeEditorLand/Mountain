//! # WindowDialogs::Dialog::ShowMessageRequest: show a message with a severity and commands
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   accepts the MainThread `$showMessage` shape `[severity, message, options,
//!   commands]` and the object shape `{severity, message, options, commands}`,
//!   calls `Environment.ShowMessage` with the decoded severity, message,
//!   optional action list and the ext-host `MainThreadMessageOptions` fields
//!   (`detail`, `modal`, `title`, `source`, `useCustom`, `notificationId`), and
//!   returns the selected command's numeric handle for both shapes, or `null`
//!   when dismissed, unmatched or message-only. Commands reach the provider as
//!   `{ "actions": [{ "title": ... }, ...] }` in the order the ext host offered
//!   them.
//! - `MUST` map numeric severity `2` to `Warning` and `3` to `Error`; every
//!   other value is `Info` (mechanism: `match`).
//! - `MUST` map string severities `"warning"`/`"warn"` to `Warning` and
//!   `"error"` to `Error`.
//! - `MUST` resolve a selected title to a number, not a title string: the ext
//!   host's `$showMessage` reply is `number | undefined` and indexes the
//!   original `commands`/`items` array with it (mechanism: `ActionHandle`).
//! - `MUST` forward `detail` and `modal` so Sky can show a modal prompt with
//!   the detail text (mechanism: `MessageOptions` +
//!   `ShowMessage::ActionTitles`).
//! - State machine: `Requested` -> `OptionsMapped` -> `Shown` ->
//!   `Selected`/`Cancelled`; a dismissed/cancelled message skips `Selected` and
//!   answers `null`.
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not validate the command handles or the options object: a `handle`
//!   that is not an unsigned integer falls back to the command's position.
//! - A selected title that matches no command title resolves to `null`.
//! - Duplicate command titles resolve to the first matching command.
//! - Severity `0` (`Ignore`) is treated as `Info`.
//! - Options fields other than `detail`, `modal`, `title`, `source`,
//!   `useCustom` and `notificationId` are not forwarded.

/// Decode the severity from an object field or positional index.
mod Severity_Of;

/// Show the message with the decoded severity and return the chosen command.
pub async fn Fn(
	RequestID: u64,

	Params: Value,

	Environment: &MountainEnvironment,
) -> Response<GenericResponse> {
	let Severity = Severity_Of::Fn(&Params);

	let Message =
		super::super::super::Parameters::Text::Fn(&Params, "message", 1);

	let Commands: Vec<Value> = match &Params {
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

	match Environment
		.ShowMessage(
			Severity,
			Message,
			super::ShowMessage::MessageOptions::Fn(&Commands, {
				let Eliminated: Option<&Value> = match &Params {
					Value::Array(Items) => {
						Items.get(2).filter(|Each| Each.is_object())
					},

					Value::Object(Map) => {
						Map.get("options").filter(|Each| Each.is_object())
					},

					_ => None,
				};

				Eliminated
			}),
		)
		.await
	{
		Ok(Some(Selected)) => {
			let Handle =
				super::ShowMessage::ActionHandle::Fn(&Commands, &Selected)
					.map_or(Value::Null, |Handle| json!(Handle));

			super::super::super::FileSystem::Ok::Fn(RequestID, &Handle)
		},

		Ok(None) => {
			super::super::super::FileSystem::Ok::Fn(RequestID, &Value::Null)
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{
	DTO::Severity,
	Provider::UserInterfaceProviderTrait as _,
};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
