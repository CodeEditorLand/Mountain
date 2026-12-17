//! # Mountain::Binary::IPC::WindConfigurationCommand
//!
//! ## What this is
//!
//! Tauri command `MountainGetWindDesktopConfiguration`: returns the Wind
//! desktop configuration for frontend initialisation via `ConfigurationBridge`.
//!
//! ## What it refuses
//!
//! - Load failures propagate; serialisation failures:
//!   `"Failed to serialize configuration: …"`.

use serde_json::{Value, to_value};
use tauri::AppHandle;

/// Get Wind desktop configuration.
///
/// Retrieves the Wind desktop configuration for frontend initialization.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns Wind configuration JSON, or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Configuration cannot be loaded
/// - Serialization fails
#[tauri::command]
pub async fn MountainGetWindDesktopConfiguration(
	app_handle:AppHandle,
) -> Result<Value, String> {
	let config = crate::IPC::ConfigurationBridge::mountain_get_wind_desktop_configuration(app_handle).await?;

	to_value(&config)
		.map_err(|e| format!("Failed to serialize configuration: {}", e))
}
