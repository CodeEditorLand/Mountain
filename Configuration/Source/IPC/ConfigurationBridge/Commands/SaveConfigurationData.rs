

/// Tauri command to save configuration data from Wind frontend
///
/// # Errors
/// Returns a string error when the runtime is absent, validation rejects the
/// payload or a provider write fails.
#[tauri::command]
pub async fn save_configuration_data(
	app_handle:tauri::AppHandle,

	config_data:serde_json::Value,
) -> Result<(), String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: save_configuration_data"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			// Update Mountain configuration with the new data
			ConfigurationBridge::new(runtime.inner().clone())
				.UpdateMountainConfiguration(config_data)
				.await?;

			dev_log!(
				"config",
				"[ConfigurationBridge] Configuration data saved successfully"
			);

			Ok(())
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}

use std::sync::Arc;


use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Provider::Trait as _,
	},
	Environment::Requires::Trait as _,
};

use serde::{Deserialize, Serialize};

use tauri::Manager;

use sha2::Digest;


use crate::{
	IPC::WindServiceAdapters::{
		WindDesktopConfiguration::Struct as WindDesktopConfiguration,
		WindServiceAdapter::Struct as WindServiceAdapter,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::IPC::ConfigurationBridge::Struct as ConfigurationBridge;
