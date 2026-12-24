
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


/// Tauri command to get configuration status
///
/// # Errors
/// Returns a string error when the runtime is absent or reading the
/// configuration fails.
#[tauri::command]
pub async fn mountain_get_configuration_status(
	app_handle:tauri::AppHandle,
) -> Result<serde_json::Value, String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: get_configuration_status"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			ConfigurationBridge::new(runtime.inner().clone())
				.GetConfigurationStatus()
				.await
				.map(|status| {
					serde_json::to_value(status)
						.unwrap_or(serde_json::Value::Null)
				})
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}
