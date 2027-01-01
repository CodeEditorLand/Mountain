//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingAdd: register a dynamic keybinding
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `keybinding:add`; reads argument 0 (command id), argument 1 (key
//!   expression) and optional argument 2 (when clause), registers them on the
//!   keybindings feature state and returns `null`.
//! - `MUST` replace any existing dynamic entry for the same command id
//!   (mechanism: `KeybindingState::AddKeybinding` retain-then-push).
//! - Refuses a missing or non-string command id by returning `"keybinding:add
//!   requires commandID"` (mechanism: `M!`/`Require`).
//! - Refuses a missing or non-string key expression by returning
//!   `"keybinding:add requires keybinding"` (mechanism: `M!`/`Require`).
//!
//! ## Limits
//!
//! - Does not validate the key expression or the when clause.
//! - A missing or non-string third argument is stored as no when clause
//!   (`None`).

/// Registers one dynamic keybinding from the argument list.
///
/// # Errors
///
/// Returns `keybinding:add requires commandID` when argument 0 is missing or
/// not a string, and `keybinding:add requires keybinding` when argument 1 is
/// missing or not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let CommandID = M!(
		Arguments
			|> First
			|> Texted
			|> Require("keybinding:add requires commandID")
	)?
	.to_owned();

	let Keybinding = M!(
		Arguments
			|> Key(1)
			|> Texted
			|> Require("keybinding:add requires keybinding")
	)?
	.to_owned();

	let When = M!(Arguments |> Key(2) |> Texted |> Map(str::to_owned));

	// Under `ReactorKeybindings` the state writer is async (it awaits the
	// keybinding actor's reply); default mode keeps the original synchronous
	// call.
	#[cfg(not(feature = "ReactorKeybindings"))]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.AddKeybinding(CommandID, Keybinding, When);

	#[cfg(feature = "ReactorKeybindings")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.AddKeybinding(CommandID, Keybinding, When)
		.await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:KeybindingAdd",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
