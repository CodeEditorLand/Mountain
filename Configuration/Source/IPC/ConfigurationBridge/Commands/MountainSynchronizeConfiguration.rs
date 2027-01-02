//! # LibraryMountain::IPC::ConfigurationBridge::Commands::MountainSynchronizeConfiguration: tauri command to synchronize configuration

/// Tauri command to synchronize configuration
///
/// # Errors
/// Returns a string error when the runtime is absent or synchronization fails.
#[tauri::command]
pub async fn mountain_synchronize_configuration(
	app_handle: tauri::AppHandle,
) -> Result<serde_json::Value, String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: synchronize_configuration"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			ConfigurationBridge::new(runtime.inner().clone())
				.SynchronizeConfiguration()
				.await
				.map(|_| serde_json::json!({ "status": "success" }))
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
