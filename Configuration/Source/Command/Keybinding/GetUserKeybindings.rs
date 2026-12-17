//! # Mountain::Command::Keybinding::GetUserKeybindings
//!
//! ## What this is
//!
//! Tauri command `GetUserKeybindings`: returns user overrides from
//! `keybindings.json` in the app config directory as `{keybindings: [...]}`,
//! including `-command` unbind rules, so the shortcuts UI can show and edit
//! them.
//!
//! ## What it refuses
//!
//! - A missing, non-array or malformed file: empty list (absent is the normal
//!   first-run state); config-dir failure: formatted error.

use std::sync::Arc;

use CommonLibrary::{
	Effect::RunTime::Trait as _,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime as Runtime,
	dev_log,
};

#[command]
/// Gets user keybindings.
pub async fn GetUserKeybindings(
	ApplicationHandle:AppHandle<Wry>,
) -> Result<Value, String> {
	dev_log!("keybinding", "getting user keybindings for UI");

	let RunTime = ApplicationHandle.state::<Arc<Runtime>>().inner().clone();

	let UserKeybindingsPath = ApplicationHandle
		.path()
		.app_config_dir()
		.map_err(|Error| format!("Cannot find app config dir: {}", Error))?
		.join("keybindings.json");

	let Keybindings = match RunTime.Run(ReadFile(UserKeybindingsPath)).await {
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
	};

	Ok(json!({ "keybindings": Keybindings }))
}
