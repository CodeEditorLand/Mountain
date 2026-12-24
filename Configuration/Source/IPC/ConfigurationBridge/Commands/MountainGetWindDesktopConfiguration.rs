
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


/// Tauri command to get Wind desktop configuration
///
/// # Errors
/// Returns a string error when the runtime is absent or the bridge cannot read
/// or convert the configuration.
#[tauri::command]
pub async fn mountain_get_wind_desktop_configuration(
	app_handle:tauri::AppHandle,
) -> Result<WindDesktopConfiguration, String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: get_wind_desktop_configuration"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			let bridge = ConfigurationBridge::new(runtime.inner().clone());

			bridge.GetWindDesktopConfiguration().await
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}
