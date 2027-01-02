//! # LibraryMountain::Binary::IPC::Configuration::ConfigurationSyncCommand: triggers configuration synchronisation across sources through the bridge and returns the sync status
//!
//! ## Contract
//!
//! - `MountainSynchronizeConfiguration(app_handle) -> Result<Value, String>`:
//!   triggers configuration synchronisation across sources through
//!   `ConfigurationBridge` and returns the sync status.
//! - Refuses sync failures with bridge error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not resolve configuration conflicts locally; delegates to the bridge.

/// Triggers configuration synchronisation across sources through the bridge
/// and returns the sync status.
///
/// # Errors
///
/// Returns an error if the bridge cannot synchronise the configuration
/// sources.
#[tauri::command]
pub async fn MountainSynchronizeConfiguration(
	app_handle: AppHandle,
) -> Result<Value, String> {
	crate::IPC::ConfigurationBridge::Commands::MountainSynchronizeConfiguration::mountain_synchronize_configuration(
		app_handle,
	)
	.await
}

use serde_json::Value;
use tauri::AppHandle;
