//! # WindowDialogs::Dialog::ShowInputBox: ask for one line of input
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   builds an `InputBox` from the options carried by `Params`, asks
//!   `Environment.ShowInputBox`, and returns the entered text or `null`.
//! - `MUST` forward every ext-host `InputBoxOptions` field: `title`,
//!   `ignoreFocusOut`, `password`/`isPassword`, `placeHolder`/`placeholder`,
//!   `prompt`, `value` and `valueSelection` (mechanism: `Options_Of` +
//!   `Flag_Of`/`Text_Of`/`Selection_Of`).
//! - State machine: `Requested` -> `OptionsMapped` -> `Shown` ->
//!   `Selected`/`Cancelled`; a cancelled input box answers `null` (mechanism:
//!   `match` on the provider's `Ok(None)`).
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - `IsPassword` is `Some(<Flag>)` only when `password`/`isPassword` is
//!   present; `IgnoreFocusOut` and `Title` stay `None` when absent.
//! - Absent or empty text fields stay `None` rather than becoming `""`
//!   (mechanism: `Text_Of`).
//! - Malformed or out-of-range `valueSelection` pairs are ignored rather than
//!   rejected.
//! - A missing first parameter leaves every text field `None`.

/// Show an input box built from the first parameter and return its text.
pub async fn Fn(
	RequestID: u64,

	Params: Value,

	Environment: &MountainEnvironment,
) -> Response<GenericResponse> {
	let Options = Options_Of(&Params);

	match Environment
		.ShowInputBox(Some(InputBox::DTOInputBoxRowType {
			IgnoreFocusOut: Flag_Of(Options, "ignoreFocusOut")
				.or_else(|| Flag_Of(Options, "IgnoreFocusOut")),

			IsPassword: Flag_Of(Options, "password")
				.or_else(|| Flag_Of(Options, "isPassword"))
				.or_else(|| Flag_Of(Options, "Password")),

			PlaceHolder: Text_Of(Options, "placeHolder")
				.or_else(|| Text_Of(Options, "placeholder"))
				.or_else(|| Text_Of(Options, "PlaceHolder")),

			Prompt: Text_Of(Options, "prompt")
				.or_else(|| Text_Of(Options, "Prompt")),

			Title: Text_Of(Options, "title")
				.or_else(|| Text_Of(Options, "Title")),

			Value: Text_Of(Options, "value")
				.or_else(|| Text_Of(Options, "Value")),

			ValueSelection: Selection_Of(Options),
		}))
		.await
	{
		Ok(Some(Text)) => {
			super::super::super::FileSystem::Ok::Fn(RequestID, &json!(Text))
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

/// Reads an optional `[start, end]` character-offset pair from the options
/// object; malformed or out-of-range pairs are ignored.
fn Selection_Of(Options: &Value) -> Option<(u32, u32)> {
	let Pair = Options
		.get("valueSelection")
		.or_else(|| Options.get("ValueSelection"))?
		.as_array()?;

	if Pair.len() != 2 {
		return None;
	}

	let Start = u32::try_from(Pair[0].as_u64()?).ok()?;

	Some((Start, u32::try_from(Pair[1].as_u64()?).ok()?))
}

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{
	DTO::InputBox,
	Provider,
	Provider::UserInterfaceProviderTrait as _,
};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use super::ShowOpenDialog::{
	Flag_Of::Fn as Flag_Of,
	Options_Of::Fn as Options_Of,
	Text_Of::Fn as Text_Of,
};
