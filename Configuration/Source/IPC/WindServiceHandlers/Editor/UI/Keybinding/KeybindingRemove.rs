//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingRemove: remove dynamic keybindings for a command
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `keybinding:remove`; removes every dynamic entry whose command id equals
//!   argument 0 and returns `null`.
//! - Refuses a missing or non-string command id by returning
//!   `"keybinding:remove requires commandID"` (mechanism: `Option`/`ok_or`).
//!
//! ## Limits
//!
//! - Removes only dynamic entries; extension and user keybindings are
//!   untouched.
//! - Removing an unbound command id succeeds and returns `null`.

/// Removes every dynamic keybinding registered for a command id.
///
/// # Errors
///
/// Returns `keybinding:remove requires commandID` when argument 0 is missing
/// or not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let CommandID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("keybinding:remove requires commandID".to_string())?;

	// Under `ReactorKeybindings` the state writer is async (it awaits the
	// keybinding actor's reply); default mode keeps the original synchronous
	// call.
	#[cfg(not(feature = "ReactorKeybindings"))]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.RemoveKeybinding(CommandID);

	#[cfg(feature = "ReactorKeybindings")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.RemoveKeybinding(CommandID)
		.await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:KeybindingRemove",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
