//! # LibraryMountain::Binary::IPC::Configuration::ConfigurationDataCommand::SaveConfigurationData: persist configuration data
//!
//! ## Contract
//!
//! - `SaveConfigurationData(app, config_data) -> Result<(), String>`: persists
//!   configuration data through `ConfigurationBridge`.
//!
//! ## Limits
//!
//! - Delegates all validation and file access to `ConfigurationBridge`.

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

	crate::IPC::ConfigurationBridge::Commands::SaveConfigurationData::save_configuration_data(app, config_data)
		.await
}

use serde_json::Value;

use tauri::AppHandle;
