//! # LibraryMountain::Binary::IPC::Configuration::WindConfigurationCommand: Wind desktop config IPC
//!
//! ## Contract
//!
//! - `MountainGetWindDesktopConfiguration(AppHandle) -> Result<Value, String>`:
//!   returns the Wind desktop configuration from
//!   `ConfigurationBridge::mountain_get_wind_desktop_configuration` as JSON.
//! - Refuses load or serialisation failures with `Err(String)` (mechanism:
//!   `Result` via `?` and `M!` with context `Failed to serialize
//!   configuration`).
//!
//! ## Limits
//!
//! - Does not validate the configuration shape; it forwards whatever the bridge
//!   returns.
//! - `External contract:` the `#[tauri::command]` name is the wire name.

/// Get Wind desktop configuration for frontend initialisation.
///
/// # Errors
///
/// Returns an error string if the configuration cannot be loaded or serialised
/// to JSON.
#[tauri::command]
pub async fn MountainGetWindDesktopConfiguration(
	app_handle:AppHandle,
) -> Result<Value, String> {

	let config = crate::IPC::ConfigurationBridge::Commands::MountainGetWindDesktopConfiguration::mountain_get_wind_desktop_configuration(app_handle).await?;

	M!(to_value(&config) |> Context("Failed to serialize configuration"))
}

use serde_json::{Value, to_value};

use tauri::AppHandle;
