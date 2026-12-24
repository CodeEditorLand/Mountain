

/// Tauri command to synchronize configuration
///
/// # Errors
/// Returns a string error when the runtime is absent or synchronization fails.
#[tauri::command]
pub async fn mountain_synchronize_configuration(
	app_handle:tauri::AppHandle,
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
