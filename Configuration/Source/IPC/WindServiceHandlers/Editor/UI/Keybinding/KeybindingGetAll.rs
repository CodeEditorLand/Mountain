//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingGetAll: return every dynamic keybinding
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `keybinding:getAll`; returns the keybindings feature state's dynamic
//!   entries as a JSON array.
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Reads only dynamic entries held in application state; static extension
//!   contributions and user `keybindings.json` rules are not included.
//! - Entry order is insertion order; each entry serializes with `CommandID`,
//!   `Keybinding`, `When` and optional `Source`.

/// Returns all dynamic keybinding entries.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	Ok(json!(
		RunTime
			.Environment
			.ApplicationState
			.Feature
			.Keybindings
			.GetAllKeybindings()
	))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
