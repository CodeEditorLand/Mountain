//! # LibraryMountain::Binary::IPC::ConfigurationDataCommand: configuration data commands
//!
//! ## Contract
//!
//! - `GetConfigurationData(app) -> Result<Value, String>`: loads the current
//!   Wind configuration data through `ConfigurationBridge`.
//! - `SaveConfigurationData(app, config_data) -> Result<(), String>`: persists
//!   configuration data through `ConfigurationBridge`.
//! - Refuses load, validation and persistence failures with bridge error
//!   strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Delegates all validation and file access to `ConfigurationBridge`.

use serde_json::Value;

use tauri::AppHandle;

/// Returns the current configuration data as JSON for display and editing in
/// Wind.
///
/// # Errors
///
/// Returns an error if the bridge cannot load the configuration.
#[tauri::command]
pub async fn GetConfigurationData(app:AppHandle) -> Result<Value, String> {

	crate::IPC::ConfigurationBridge::get_configuration_data(app).await
}

/// Persists configuration data supplied by the Wind frontend.
///
/// # Errors
///
/// Returns an error if validation or persistence fails in the bridge.
#[tauri::command]
pub async fn SaveConfigurationData(
	app:AppHandle,

	config_data:Value,
) -> Result<(), String> {

	crate::IPC::ConfigurationBridge::save_configuration_data(app, config_data)
		.await
}
