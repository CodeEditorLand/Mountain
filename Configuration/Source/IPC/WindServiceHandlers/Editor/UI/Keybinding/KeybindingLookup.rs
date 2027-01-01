//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingLookup: look up one dynamic keybinding
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `keybinding:lookup`; returns the stored key expression string for the
//!   command id in argument 0, or `null` when none is registered.
//! - Refuses a missing or non-string command id by returning
//!   `"keybinding:lookup requires commandID"` (mechanism: `Option`/`ok_or`).
//!
//! ## Limits
//!
//! - Reads only dynamic entries; extension and user keybindings are not
//!   consulted.
//! - When several entries share a command id, returns the first matching
//!   entry's key expression (mechanism: `KeybindingState::LookupKeybinding`).
//! - Always returns `Ok` for a valid command id, even when nothing is bound
//!   (`null`).

/// Returns the key expression stored for a command id, or `null`.
///
/// # Errors
///
/// Returns `keybinding:lookup requires commandID` when argument 0 is missing
/// or not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Binding = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.LookupKeybinding(
			Arguments
				.first()
				.and_then(|V| V.as_str())
				.ok_or("keybinding:lookup requires commandID".to_string())?,
		);

	Ok(Binding.map(|B| json!(B)).unwrap_or(Value::Null))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
