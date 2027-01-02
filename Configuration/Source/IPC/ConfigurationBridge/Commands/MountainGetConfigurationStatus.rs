//! # LibraryMountain::IPC::ConfigurationBridge::Commands::MountainGetConfigurationStatus: tauri command to get configuration status

/// Tauri command to get configuration status
///
/// # Errors
/// Returns a string error when the runtime is absent or reading the
/// configuration fails.
#[tauri::command]
pub async fn mountain_get_configuration_status(
	app_handle: tauri::AppHandle,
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
