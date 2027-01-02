//! # LibraryMountain::IPC::ConfigurationBridge::Commands::GetConfigurationData: tauri command to get configuration data for Wind frontend

/// Tauri command to get configuration data for Wind frontend
///
/// # Errors
/// Returns a string error when the runtime is absent or reading Mountain's
/// configuration fails.
#[tauri::command]
pub async fn get_configuration_data(
	app_handle: tauri::AppHandle,
) -> Result<serde_json::Value, String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: get_configuration_data"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			let bridge = ConfigurationBridge::new(runtime.inner().clone());

			// Get Mountain's current configuration
			let mountain_config = bridge.GetMountainConfiguration().await?;

			// Shape the configuration for the Wind frontend

			dev_log!(
				"config",
				"[ConfigurationBridge] Configuration data retrieved \
				 successfully"
			);

			Ok(serde_json::json!({
				"application": mountain_config.clone(),
				"profile": mountain_config.clone(),
				"workspace": mountain_config.clone()
			}))
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Provider::ConfigurationProvider as _,
	},
	Environment::Requires::EnvironmentRequires as _,
};
use serde::{Deserialize, Serialize};
use tauri::Manager;

use crate::{
	IPC::{
		ConfigurationBridge::IPCConfigurationBridge as ConfigurationBridge,
		WindServiceAdapters::{
			WindDesktopConfiguration::WindServiceAdaptersWindDesktopConfiguration as WindDesktopConfiguration,
			WindServiceAdapter::WindServiceAdaptersWindServiceAdapter as WindServiceAdapter,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
