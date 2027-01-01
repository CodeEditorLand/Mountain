//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::QuickInput::QuickInputShowInputBox: show an input box
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `quickInput:showInputBox`; builds `InputBox::DTOInputBoxRowType` from the
//!   object in argument 0 (`prompt`, `placeholder`, `password`, `value`,
//!   `valueSelection`, `title`, `ignoreFocusOut`), calls `ShowInputBox` and
//!   returns the entered string, or `null` when cancelled.
//! - `MUST` treat a missing or non-string option as `None`, with `password`
//!   defaulting to `false` (mechanism: `M!`/`Texted`/`Flagged`/`Default`).
//! - Refuses a provider failure by returning `"quickInput:showInputBox failed:
//!   <error>"` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not validate the option values or anything beyond the provider call.

/// Shows an input box built from argument 0 and returns the entered text.
///
/// # Errors
///
/// Returns `quickInput:showInputBox failed: <error>` when the provider fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let ValueSelection = Selection_Of(&Arguments);

	let Result = RunTime
		.Environment
		.ShowInputBox(Some(InputBox::DTOInputBoxRowType {
			IgnoreFocusOut: Some(M!(
				Arguments
					|> First
					|> Child("ignoreFocusOut")
					|> Flagged
					|> Default
			)),

			IsPassword: Some(M!(
				Arguments
					|> First
					|> Child("password")
					|> Flagged
					|> Default
			)),

			PlaceHolder: M!(
				Arguments
					|> First
					|> Child("placeholder")
					|> Texted
					|> Map(|S| S.to_string())
			),

			Prompt: M!(
				Arguments
					|> First
					|> Child("prompt")
					|> Texted
					|> Map(|S| S.to_string())
			),

			Title: M!(
				Arguments
					|> First
					|> Child("title")
					|> Texted
					|> Map(|S| S.to_string())
			),

			Value: M!(
				Arguments
					|> First
					|> Child("value")
					|> Texted
					|> Map(|S| S.to_string())
			),

			ValueSelection,
		}))
		.await
		.map_err(|Error| {
			format!("quickInput:showInputBox failed: {}", Error)
		})?;

	use Common::UserInterface::{
		DTO::InputBox,
		Provider::UserInterfaceProviderTrait as _,
	};

	Ok(Result.map(|S| json!(S)).unwrap_or(Value::Null))
}

/// Reads an optional `[start, end]` character-offset pair from the first
/// argument object; malformed or out-of-range pairs are ignored.
fn Selection_Of(Arguments: &[Value]) -> Option<(u32, u32)> {
	let Pair = Arguments.first()?.get("valueSelection")?.as_array()?;

	if Pair.len() != 2 {
		return None;
	}

	let Start = u32::try_from(Pair[0].as_u64()?).ok()?;

	Some((Start, u32::try_from(Pair[1].as_u64()?).ok()?))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
