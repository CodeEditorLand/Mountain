//! # LibraryMountain::Command::Keybinding::GetUserKeybindings: user keybindings
//!
//! ## Contract
//!
//! - `GetUserKeybindings(<ApplicationHandle>) -> Result<Value, String>`: reads
//!   `keybindings.json` from the Tauri app config dir and returns `{
//!   "keybindings": [...] }`.
//! - Refuses a missing, non-array or malformed file with an empty list; refuses
//!   an unresolvable config directory with an `Err` carrying `Cannot find app
//!   config dir` (mechanism: `match`/`Context`).
//!
//! ## Limits
//!
//! - Does not validate individual entries or expand `-command` unbinds; the
//!   file's array is returned verbatim.
//! - Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.

#[command]
/// Returns the user keybindings from `keybindings.json`.
///
/// A missing, non-array or malformed file yields an empty list.
///
/// # Errors
///
/// Returns an error when the Tauri app config directory cannot be resolved.
///
/// # Panics
///
/// Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.
pub async fn GetUserKeybindings(
	ApplicationHandle: AppHandle<Wry>,
) -> Result<Value, String> {
	dev_log!("keybinding", "getting user keybindings for UI");

	let ConfigDirectory = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(&ApplicationHandle)
		.map_err(|Error| format!("Cannot find app config dir: {}", Error))?;

	let KeybindingsFile = ConfigDirectory
		.join(Common::Profile::Layout::File::KeybindingsFile::Const);

	Ok(
		json!({ "keybindings": (match ApplicationHandle.state::<Arc<Runtime>>().inner().clone().Run(ReadFile(KeybindingsFile)).await {
		Ok(Content) => {
			match serde_json::from_slice::<Value>(&Content) {
				Ok(Value::Array(Rules)) => Rules,

				Ok(_) => {
					dev_log!(
						"keybinding",

						"warn: keybindings.json is not an array"
					);

					Vec::new()
				},

				Err(Error) => {
					dev_log!(
						"keybinding",

						"warn: keybindings.json is malformed: {}",

						Error
					);

					Vec::new()
				},
			}
		},

		// Absent file is the normal first-run state.
		Err(_) => Vec::new(),
	}) }),
	)
}

use std::sync::Arc;

use Common::{
	Effect::RunTime::EffectRunTime as _,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as Runtime,
	dev_log,
};
