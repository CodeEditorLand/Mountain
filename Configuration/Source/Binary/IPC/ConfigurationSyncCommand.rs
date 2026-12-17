//! # Mountain::Binary::IPC::ConfigurationSyncCommand
//!
//! ## What this is
//!
//! Tauri command `MountainSynchronizeConfiguration`: triggers configuration
//! synchronisation across sources through `ConfigurationBridge` and returns the
//! sync status.
//!
//! ## What it refuses
//!
//! - Nothing locally: sync failures propagate as strings.

use serde_json::Value;
use tauri::AppHandle;

/// Synchronize configuration.
///
/// This command triggers a configuration synchronization between different
/// configuration sources through the ConfigurationBridge.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns a JSON response indicating sync status, or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Sync process fails
/// - Network connectivity issues
/// - Configuration conflicts cannot be resolved
#[tauri::command]
pub async fn MountainSynchronizeConfiguration(
	app_handle:AppHandle,
) -> Result<Value, String> {
	crate::IPC::ConfigurationBridge::mountain_synchronize_configuration(
		app_handle,
	)
	.await
}
