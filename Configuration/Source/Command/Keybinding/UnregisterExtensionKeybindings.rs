//! # Mountain::Command::Keybinding::UnregisterExtensionKeybindings
//!
//! ## What this is
//!
//! Tauri command `UnregisterExtensionKeybindings`: removes every dynamic
//! keybinding whose `Source` tag matches the extension (as written by
//! `RegisterExtensionKeybindings`) and returns `{ success, removed }`.
//!
//! ## What it refuses
//!
//! - Nothing locally: an unknown extension removes zero entries.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime as Runtime,
	dev_log,
};

#[command]
/// Unregisters extension keybindings.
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
