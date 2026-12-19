//! # Mountain::Command::Keybinding::UnregisterExtensionKeybindings: extension keybindings
//!
//! ## Contract
//!
//! - `UnregisterExtensionKeybindings(<ApplicationHandle>,
//!   <ExtensionIdentifier>) -> Result<Value, String>`: removes every dynamic
//!   keybinding whose `Source` equals the extension id (as written by
//!   `RegisterExtensionKeybindings`) and returns `{ success, removed }`.
//! - Never returns `Err`: an unknown extension removes zero entries
//!   (mechanism: `RemoveKeybindingsBySource` returns the removed count).
//!
//! ## Limits
//!
//! - Does not distinguish extension-registered entries from other sources
//!   that happen to share the same source string.
//! - Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime as Runtime,
	dev_log,
};

#[command]
/// Removes the dynamic keybindings tagged with an extension id.
///
/// # Panics
///
/// Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.
pub async fn UnregisterExtensionKeybindings(
	ApplicationHandle:AppHandle<Wry>,

	ExtensionIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"keybinding",
		"unregistering keybindings for extension: {}",
		ExtensionIdentifier
	);

	let RunTime = ApplicationHandle.state::<Arc<Runtime>>().inner().clone();

	let Removed = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.RemoveKeybindingsBySource(&ExtensionIdentifier);

	Ok(json!({ "removed": Removed, "success": true }))
}
