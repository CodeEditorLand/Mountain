//! # LibraryMountain::Binary::IPC::Configuration::WorkbenchConfigurationCommand: workbench config IPC
//!
//! ## Contract
//!
//! - `MountainGetWorkbenchConfiguration(AppHandle,
//!   State<Arc<ApplicationState>>) -> Result<Value, String>`: builds the
//!   initial sandbox configuration for Sky via
//!   `InitializationData::Sandbox::ConstructSandboxConfiguration::Fn` and
//!   returns it as JSON.
//! - Refuses construction failures with `Err(String)` after logging the error
//!   (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not retry or fall back to a partial configuration on failure.
//! - `External contract:` the `#[tauri::command]` name is the wire name.

/// Provides the initial workbench configuration to the Sky frontend.
///
/// Called by the frontend during initialisation to receive the sandbox
/// configuration including workspace folders, settings, and other application
/// state needed to bootstrap the UI.
///
/// # Errors
///
/// Returns an error string if configuration construction fails (file system
/// errors, JSON parsing, state locking).
#[tauri::command]
pub async fn MountainGetWorkbenchConfiguration(
	ApplicationHandle:AppHandle,

	State:State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {

	dev_log!("ipc", "[IPC] [WorkbenchConfig] Request received.");

	dev_log!(
		"ipc",

		"[IPC] [WorkbenchConfig] Constructing sandbox configuration..."
	);

	dev_log!("ipc", "[IPC] [WorkbenchConfig] Success. Returning payload.");

	Ok(InitializationData::Sandbox::ConstructSandboxConfiguration::Fn(
		&ApplicationHandle,

		State.inner(),
	)
	.await
	.map_err(|Error| {
		dev_log!("ipc", "[IPC] [WorkbenchConfig] Failed: {}", Error);

		Error.to_string()
	})?)
}

use std::sync::Arc;

use tauri::{AppHandle, State};

use serde_json::Value;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	ProcessManagement::InitializationData,
	dev_log,
};
