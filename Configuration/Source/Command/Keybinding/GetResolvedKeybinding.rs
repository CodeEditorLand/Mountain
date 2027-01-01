//! # LibraryMountain::Command::Keybinding::GetResolvedKeybinding: resolved keybindings
//!
//! ## Contract
//!
//! - `GetResolvedKeybinding(<ApplicationHandle>) -> Result<Value, String>`:
//!   returns the final resolved keybindings (defaults, extension contributions
//!   and user overrides) from the run time's keybinding provider.
//! - Refuses a provider failure: returned as `Err(<message>)` (mechanism:
//!   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not weight or filter the rules itself; the provider owns resolution.
//! - Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.

#[command]
/// Returns the final resolved keybindings for the shortcuts UI.
///
/// # Errors
///
/// Returns the provider's error as a string.
///
/// # Panics
///
/// Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.
pub async fn GetResolvedKeybinding(
	ApplicationHandle: AppHandle<Wry>,
) -> Result<Value, String> {
	dev_log!("keybinding", "getting resolved keybindings for UI");

	{
		let Eliminated: Arc<dyn Keybinding::WorkbenchKeybinding> =
			ApplicationHandle
				.state::<Arc<Runtime>>()
				.inner()
				.clone()
				.Environment
				.Require();

		Eliminated
	}
	.GetResolvedKeybinding()
	.await
	.map_err(|Error| Error.to_string())
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
};
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as Runtime,
	dev_log,
};
