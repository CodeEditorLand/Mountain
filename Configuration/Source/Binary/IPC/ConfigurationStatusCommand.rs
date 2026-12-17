//! # Mountain::Binary::IPC::ConfigurationStatusCommand
//!
//! ## What this is
//!
//! Tauri command `MountainGetConfigurationStatus`: returns the current
//! configuration state (sources, validation results, pending changes) via
//! `ConfigurationBridge`.
//!
//! ## What it refuses
//!
//! - Nothing locally: status errors propagate as strings.

use serde_json::Value;
use tauri::AppHandle;

/// Get configuration status.
///
/// This command retrieves the current status of the configuration
/// including validation state and pending changes.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns a JSON object with configuration status, or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Status cannot be retrieved
#[tauri::command]
pub async fn MountainGetConfigurationStatus(
	app_handle:AppHandle,
) -> Result<Value, String> {
	crate::IPC::ConfigurationBridge::mountain_get_configuration_status(
		app_handle,
	)
	.await
}
