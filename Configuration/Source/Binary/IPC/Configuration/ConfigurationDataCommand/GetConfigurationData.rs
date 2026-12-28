//! # LibraryMountain::Binary::IPC::Configuration::ConfigurationDataCommand::GetConfigurationData: load configuration data
//!
//! ## Contract
//!
//! - `GetConfigurationData(app) -> Result<Value, String>`: loads the current
//!   Wind configuration data through `ConfigurationBridge`.
//!
//! ## Limits
//!
//! - Delegates all validation and file access to `ConfigurationBridge`.

/// Returns the current configuration data as JSON for display and editing in
/// Wind.
///
/// # Errors
///
/// Returns an error if the bridge cannot load the configuration.
#[tauri::command]
pub async fn GetConfigurationData(app:AppHandle) -> Result<Value, String> {

	crate::IPC::ConfigurationBridge::Commands::GetConfigurationData::get_configuration_data(app).await
}

use serde_json::Value;

use tauri::AppHandle;
