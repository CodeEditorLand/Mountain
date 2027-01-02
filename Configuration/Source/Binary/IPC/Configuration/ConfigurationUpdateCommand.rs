//! # LibraryMountain::Binary::IPC::Configuration::ConfigurationUpdateCommand: applies configuration updates from the Wind frontend through the bridge
//!
//! ## Contract
//!
//! - `MountainUpdateConfigurationFromWind(app_handle, config) -> Result<Value,
//!   String>`: applies configuration updates from Wind through
//!   `ConfigurationBridge` and returns `Value::Null` on success.
//! - Refuses invalid structure and persistence failures with bridge error
//!   strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Returns no updated configuration; only `null` on success.

/// Applies configuration updates from the Wind frontend through the bridge and
/// returns `null`.
///
/// # Errors
///
/// Returns an error if the structure is invalid or the update cannot be
/// persisted.
#[tauri::command]
pub async fn MountainUpdateConfigurationFromWind(
	app_handle: AppHandle,

	config: Value,
) -> Result<Value, String> {
	crate::IPC::ConfigurationBridge::Commands::MountainUpdateConfigurationFromWind::mountain_update_configuration_from_wind(
		app_handle, config,
	)
	.await?;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"BinaryIPC:ConfigurationUpdateCommand",
		),
	)
}

use serde_json::Value;
use tauri::AppHandle;
