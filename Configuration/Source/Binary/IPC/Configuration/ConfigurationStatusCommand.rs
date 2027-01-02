//! # LibraryMountain::Binary::IPC::Configuration::ConfigurationStatusCommand: returns the current configuration status, including validation state and pending changes
//!
//! ## Contract
//!
//! - `MountainGetConfigurationStatus(app_handle) -> Result<Value, String>`:
//!   returns the current configuration state (sources, validation results,
//!   pending changes) through `ConfigurationBridge`.
//! - Refuses status failures with bridge error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not compute or cache status locally; delegates to the bridge.

/// Returns the current configuration status, including validation state and
/// pending changes.
///
/// # Errors
///
/// Returns an error if the bridge cannot retrieve the status.
#[tauri::command]
pub async fn MountainGetConfigurationStatus(
	app_handle: AppHandle,
) -> Result<Value, String> {
	crate::IPC::ConfigurationBridge::Commands::MountainGetConfigurationStatus::mountain_get_configuration_status(
		app_handle,
	)
	.await
}

use serde_json::Value;
use tauri::AppHandle;
