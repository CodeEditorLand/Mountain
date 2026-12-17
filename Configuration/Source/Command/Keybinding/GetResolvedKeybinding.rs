//! # Mountain::Command::Keybinding::GetResolvedKeybinding
//!
//! ## What this is
//!
//! Tauri command `GetResolvedKeybinding`: fetches the final resolved
//! keybindings (default + extension contributions + user overrides, weighted)
//! for the keyboard shortcuts UI via the run time's keybinding provider.
//!
//! ## What it refuses
//!
//! - Provider errors: returned as error strings.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Keybinding,
	Keybinding::Provider::Trait as _,
};
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime as Runtime,
	dev_log,
};

#[command]
/// Gets resolved keybinding.
pub async fn GetResolvedKeybinding(
	ApplicationHandle:AppHandle<Wry>,
) -> Result<Value, String> {
	dev_log!("keybinding", "getting resolved keybindings for UI");

	let RunTime = ApplicationHandle.state::<Arc<Runtime>>().inner().clone();

	let Provider:Arc<dyn Keybinding::Provider::Trait> =
		RunTime.Environment.Require();

	Provider.GetResolvedKeybinding().await.map_err(|Error| Error.to_string())
}
