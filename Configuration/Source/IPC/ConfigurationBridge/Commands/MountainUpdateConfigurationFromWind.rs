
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


/// Tauri command to update configuration from Wind
///
/// # Errors
/// Returns a string error when the runtime is absent, the payload does not
/// parse or the update fails.
#[tauri::command]
pub async fn mountain_update_configuration_from_wind(
	app_handle:tauri::AppHandle,

	config:serde_json::Value,
) -> Result<(), String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: update_configuration_from_wind"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			let bridge = ConfigurationBridge::new(runtime.inner().clone());

			bridge.WindConfigurationChange(config).await
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}
