//! # LibraryMountain::IPC::ConfigurationBridge::Commands::MountainGetWindDesktopConfiguration: tauri command to get Wind desktop configuration

/// Tauri command to get Wind desktop configuration
///
/// # Errors
/// Returns a string error when the runtime is absent or the bridge cannot read
/// or convert the configuration.
#[tauri::command]
pub async fn mountain_get_wind_desktop_configuration(
	app_handle: tauri::AppHandle,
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
