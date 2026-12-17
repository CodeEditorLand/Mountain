//! # Mountain::Binary::IPC::WorkbenchConfigurationCommand
//!
//! ## What this is
//!
//! Tauri command `MountainGetWorkbenchConfiguration`: builds the initial
//! sandbox configuration for Sky via
//! `InitializationData::ConstructSandboxConfiguration` (workspace folders,
//! settings, app state) and returns it as JSON.
//!
//! ## What it refuses
//!
//! - Construction failures (file system, JSON parsing, state locking): logged
//!   and returned as strings.

use std::sync::Arc;

use tauri::{AppHandle, State};
use serde_json::Value;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	ProcessManagement::InitializationData,
	dev_log,
};

/// Provides the initial workbench configuration to the Sky frontend.
///
/// This command is called by the frontend during initialization to receive
/// the sandbox configuration including workspace folders, settings, and
/// other application state needed to bootstrap the UI.
///
/// # Arguments
///
/// * `ApplicationHandle` - Tauri application handle for accessing system
///   resources
/// * `State` - Global application state containing workspace information
///
/// # Returns
///
/// Returns a JSON object containing the workbench configuration on success,
/// or a string error message on failure.
///
/// # Errors
///
/// Returns an error string if:
/// - Configuration construction fails (file system errors, JSON parsing)
/// - State locking fails (concurrent access issues)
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

	let Config = InitializationData::ConstructSandboxConfiguration(
		&ApplicationHandle,
		State.inner(),
	)
	.await
	.map_err(|Error| {
		dev_log!("ipc", "[IPC] [WorkbenchConfig] Failed: {}", Error);

		Error.to_string()
	})?;

	dev_log!("ipc", "[IPC] [WorkbenchConfig] Success. Returning payload.");

	Ok(Config)
}
