//! # Mountain::Binary::IPC::ConfigurationUpdateCommand
//!
//! ## What this is
//!
//! Tauri command `MountainUpdateConfigurationFromWind`: accepts configuration
//! updates from Wind and applies them through `ConfigurationBridge`, returning
//! `null` on success.
//!
//! ## What it refuses
//!
//! - Invalid structure or persistence failures: error strings from the bridge.

use serde_json::Value;
use tauri::AppHandle;

/// Update configuration from Wind.
///
/// This command accepts configuration updates from the Wind frontend
/// and processes them through the ConfigurationBridge.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
/// * `config` - JSON object containing configuration updates
///
/// # Returns
///
/// Returns a JSON response confirming the update, or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Configuration structure is invalid
/// - Update cannot be persisted
#[tauri::command]
pub async fn MountainUpdateConfigurationFromWind(
	app_handle:AppHandle,

	config:Value,
) -> Result<Value, String> {
	crate::IPC::ConfigurationBridge::mountain_update_configuration_from_wind(
		app_handle, config,
	)
	.await?;

	Ok(Value::Null)
}
