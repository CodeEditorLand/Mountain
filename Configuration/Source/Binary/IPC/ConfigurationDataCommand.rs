//! # Mountain::Binary::IPC::ConfigurationDataCommand
//!
//! ## What this is
//!
//! Tauri commands `GetConfigurationData` and `SaveConfigurationData`: retrieve
//! and persist Wind configuration data through `ConfigurationBridge`.
//!
//! ## What it refuses
//!
//! - Load, validation or persistence failures: bridge error strings.

use serde_json::Value;
use tauri::AppHandle;

/// Get configuration data for Wind frontend.
///
/// Retrieves the current configuration data for display/editing in Wind.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns configuration data as JSON, or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Configuration cannot be loaded
/// - File system errors occur
#[tauri::command]
pub async fn GetConfigurationData(app:AppHandle) -> Result<Value, String> {
	crate::IPC::ConfigurationBridge::get_configuration_data(app).await
}

/// Save configuration data from Wind frontend.
///
/// Persists configuration data provided by the Wind frontend.
///
/// # Arguments
///
/// * `app` - Tauri application handle
/// * `config_data` - JSON object containing configuration data to save
///
/// # Returns
///
/// Returns success or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Configuration validation fails
/// - File system errors occur when persisting
#[tauri::command]
pub async fn SaveConfigurationData(
	app:AppHandle,

	config_data:Value,
) -> Result<(), String> {
	crate::IPC::ConfigurationBridge::save_configuration_data(app, config_data)
		.await
}
