//! # Mountain::IPC::ConfigurationBridge: Wind/Mountain configuration sync
//!
//! ## Contract
//!
//! - `ConfigurationBridge::new(runtime) -> Self`: wraps the runtime handle.
//! - `GetWindDesktopConfiguration() ->` `Result<WindDesktopConfiguration,
//!   String>`: reads Mountain's configuration and converts it through
//!   `WindServiceAdapter::ConvertToWindConfiguration`.
//! - `UpdateConfigurationFromWind(wind_config) -> Result<(), String>`: converts
//!   the Wind payload to a Mountain JSON object and writes every top-level key
//!   to the user target.
//! - `SynchronizeConfiguration() -> Result<(), String>`: reads Mountain's
//!   configuration, converts it and sends it to Wind through the IPC server.
//! - `WindConfigurationChange(new_config) -> Result<(), String>`: parses a Wind
//!   configuration value and applies it as an update.
//! - `GetConfigurationStatus() -> Result<ConfigurationStatus, String>`: reports
//!   key names, non-null validity and the current millisecond timestamp.
//! - `MUST` reject a configuration that is not a JSON object, has an empty key,
//!   or fails per-key type/range validation (`ValidateConfiguration`), and
//!   `MUST NOT` write any key before validation passes.
//! - Refuses a configuration write when `ValidateConfiguration` returns `false`
//!   (mechanism: `Result` via `M!(Guard(...))`).
//! - Refuses a Wind configuration whose `zoom_level` is outside `-8.0..=9.0` or
//!   `font_size` outside `6.0..=100.0`, whose `is_packaged`/`enable_feature` is
//!   not a boolean, whose `theme`/`platform`/`arch` is not a non-empty string,
//!   or whose other value is `null` (mechanism: `ValidateConfiguration` match).
//! - Refuses synchronization when no Tauri IPC server is registered in state
//!   (mechanism: `Result` error `"IPC Server not found"`).
//! - Tauri commands `mountain_get_wind_desktop_configuration`,
//!   `mountain_update_configuration_from_wind`,
//!   `mountain_synchronize_configuration`, `mountain_get_configuration_status`,
//!   `get_configuration_data` and `save_configuration_data` each return
//!   `Err("ApplicationRunTime not found")` when the runtime is absent
//!   (mechanism: `match` on `try_state`).
//! - `MUST` fall back to `"wind-machine-fallback"` / `"wind-session-fallback"`
//!   when machine or session ID generation fails.
//!
//! ## Limits
//!
//! - Conversion failures in `GetWindDesktopConfiguration` and
//!   `SynchronizeConfiguration` propagate as errors; they do not fall back to
//!   defaults.
//! - Machine ID generation reads `system_profiler` on macOS, `wmic` on Windows
//!   and `/etc/machine-id` or `/var/lib/dbus/machine-id` on Linux, falling back
//!   to hostname plus millisecond timestamp; other targets use the fallback
//!   only.
//! - Session IDs are the first 16 lowercase hex characters of a SHA-256 hash
//!   prefixed with `session-`; they are not a security boundary.
//! - `GetConfigurationStatus` sets `is_valid` from non-null only; it does not
//!   run `ValidateConfiguration`.
//! - The Tauri command names are wire names pinned by Sky and are not renamed.
//! - `Cohesive mechanism:` the bridge methods and the `mountain_*` commands
//!   share the runtime handle and the Wind/Mountain conversion path.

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
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Configuration bridge that handles Wind's desktop configuration needs
pub struct ConfigurationBridge {
	/// Runtime handle used to reach the configuration provider and IPC server.
	runtime:Arc<ApplicationRunTime>,
}

impl ConfigurationBridge {
	/// Create a new configuration bridge
	pub fn new(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!(
			"config",
			"[ConfigurationBridge] Creating configuration bridge"
		);

		Self { runtime }
	}

	/// Get Wind-compatible desktop configuration
	///
	/// # Errors
	/// Returns a string error when reading Mountain's configuration or
	/// converting it to the Wind shape fails.
	pub async fn GetWindDesktopConfiguration(
		&self,
	) -> Result<WindDesktopConfiguration, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Getting Wind desktop configuration"
		);

		// Get the current Mountain configuration
		let mountain_config = self.GetMountainConfiguration().await?;

		// Convert to Wind format using the service adapter
		let service_adapter = WindServiceAdapter::new(self.runtime.clone());

		let wind_config =
			service_adapter.ConvertToWindConfiguration(mountain_config).await?;

		dev_log!("config", "[ConfigurationBridge] Wind configuration ready");

		Ok(wind_config)
	}

	/// Update configuration from Wind frontend
	///
	/// # Errors
	/// Returns a string error when conversion, validation or a provider write
	/// fails.
	pub async fn UpdateConfigurationFromWind(
		&self,

		wind_config:WindDesktopConfiguration,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Updating configuration from Wind"
		);

		// Convert Wind configuration to Mountain format
		let mountain_config =
			self.ConvertToMountainConfiguration(wind_config).await?;

		// Update Mountain's configuration system
		self.UpdateMountainConfiguration(mountain_config).await?;

		dev_log!(
			"config",
			"[ConfigurationBridge] Configuration updated successfully"
		);

		Ok(())
	}

	/// Get Mountain's current configuration
	async fn GetMountainConfiguration(
		&self,
	) -> Result<serde_json::Value, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Getting Mountain configuration"
		);

		let config_provider:Arc<dyn Configuration::Provider::Trait> =
			self.runtime.Environment.Require();

		let config = M!(config_provider
			.GetConfigurationValue(None, Overrides::Struct::default())
			.await
			|> Context("Failed to get Mountain configuration"))?;

		Ok(config)
	}

	/// Update Mountain's configuration
	async fn UpdateMountainConfiguration(
		&self,

		config:serde_json::Value,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Updating Mountain configuration"
		);

		// Validate configuration before updating
		M!(Guard(
			self.ValidateConfiguration(&config),
			"Invalid configuration data".to_string()
		));

		let config_provider:Arc<dyn Configuration::Provider::Trait> =
			self.runtime.Environment.Require();

		// Update configuration values
		match config.as_object() {
			Some(obj) => {
				for (key, value) in obj {
					config_provider
						.UpdateConfigurationValue(
							key.clone(),
							value.clone(),
							Target::Enum::User,
							Overrides::Struct::default(),
							None,
						)
						.await
						.map_err(|e| {
							format!(
								"Failed to update configuration key {}: {}",
								key, e
							)
						})?;
				}
			},

			None => {},
		}

		Ok(())
	}

	/// Validate configuration data
	///
	/// Returns `false` unless `config` is a JSON object with non-empty keys and
	/// values that satisfy the per-key type and range checks.
	fn ValidateConfiguration(&self, config:&serde_json::Value) -> bool {
		// Basic validation: config must be an object
		if !config.is_object() {
			return false;
		}

		// Validate individual configuration values
		match config.as_object() {
			Some(obj) => {
				for (key, value) in obj {
					// Key validation
					if key.trim().is_empty() {
						return false;
					}

					// Value type validation
					match key.as_str() {
						"zoom_level" | "font_size" => {
							match value.as_f64() {
								Some(num) => {
									if key == "zoom_level"
										&& (num < -8.0 || num > 9.0)
									{
										return false;
									}

									if key == "font_size"
										&& (num < 6.0 || num > 100.0)
									{
										return false;
									}
								},

								None => {
									return false;
								},
							}
						},

						"is_packaged" | "enable_feature" => {
							if !value.is_boolean() {
								return false;
							}
						},

						"theme" | "platform" | "arch" => {
							if value
								.as_str()
								.map(|Text| Text.trim().is_empty())
								.unwrap_or(true)
							{
								return false;
							}
						},

						_ => {
							// Default validation: value must not be null
							if value.is_null() {
								return false;
							}
						},
					}
				}
			},

			None => {},
		}

		true
	}

	/// Convert Wind configuration to Mountain format
	async fn ConvertToMountainConfiguration(
		&self,

		wind_config:WindDesktopConfiguration,
	) -> Result<serde_json::Value, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Converting Wind config to Mountain format"
		);

		let machine_id = self.GenerateMachineID().await.unwrap_or_else(|e| {
			dev_log!(
				"config",
				"warn: [ConfigurationBridge] Failed to generate machine ID: {}",
				e
			);

			"wind-machine-fallback".to_string()
		});

		let session_id = self.GenerateSessionID().await.unwrap_or_else(|e| {
			dev_log!(
				"config",
				"warn: [ConfigurationBridge] Failed to generate session ID: {}",
				e
			);

			"wind-session-fallback".to_string()
		});

		let mountain_config = serde_json::json!({
			"app_root": wind_config.app_root,
			"arch": wind_config.arch,
			"backup_path": M!(wind_config.backup_path |> Default),
			"home_dir": wind_config.profiles.home,
			"is_packaged": wind_config.is_packaged,
			"log_level": wind_config.log_level,
			"machine_id": machine_id,
			"platform": wind_config.platform,
			"session_id": session_id,
			"tmp_dir": wind_config.temp_path,
			"user_data_dir": wind_config.user_data_path,
			"window_id": wind_config.window_id.to_string(),
			"zoom_level": wind_config.zoom_level.unwrap_or(0.0),
		});

		Ok(mountain_config)
	}

	/// Synchronize configuration between Mountain and Wind
	///
	/// # Errors
	/// Returns a string error when reading, converting or sending the
	/// configuration fails.
	pub async fn SynchronizeConfiguration(&self) -> Result<(), String> {
		dev_log!("config", "[ConfigurationBridge] Synchronizing configuration");

		// Get Mountain's current configuration
		let mountain_config = self.GetMountainConfiguration().await?;

		// Convert to Wind format
		let service_adapter = WindServiceAdapter::new(self.runtime.clone());

		let wind_config =
			service_adapter.ConvertToWindConfiguration(mountain_config).await?;

		// Send configuration to Wind via IPC
		self.SendConfigurationToWind(wind_config).await?;

		dev_log!("config", "[ConfigurationBridge] Configuration synchronized");

		Ok(())
	}

	/// Send configuration to Wind frontend via IPC
	async fn SendConfigurationToWind(
		&self,

		config:WindDesktopConfiguration,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Sending configuration to Wind"
		);

		// Get the IPC server
		match self
			.runtime
			.Environment
			.ApplicationHandle
			.try_state::<crate::IPC::TauriIPCServer::TauriIPCServer>()
		{
			Some(ipc_server) => {
				let config_json = M!(serde_json::to_value(config)
					|> Context("Failed to serialize configuration"))?;

				M!(ipc_server.send(Store::Vocabulary::IPC::Configuration_Update, config_json).await
					|> Context("Failed to send configuration to Wind"))?;
			},

			None => {
				return Err("IPC Server not found".to_string());
			},
		}

		Ok(())
	}

	/// Handle configuration changes from Wind
	///
	/// # Errors
	/// Returns a string error when the payload does not parse as a Wind
	/// configuration or the update fails.
	pub async fn WindConfigurationChange(
		&self,

		new_config:serde_json::Value,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Handling Wind configuration change"
		);

		// Parse Wind configuration
		let wind_config:WindDesktopConfiguration = M!(serde_json::from_value(new_config)
				|> Context("Failed to parse Wind configuration"))?;

		// Update Mountain configuration
		self.UpdateConfigurationFromWind(wind_config).await?;

		dev_log!(
			"config",
			"[ConfigurationBridge] Wind configuration change handled"
		);

		Ok(())
	}

	/// Get configuration status
	///
	/// # Errors
	/// Returns a string error when reading Mountain's configuration fails.
	pub async fn GetConfigurationStatus(
		&self,
	) -> Result<ConfigurationStatus, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Getting configuration status"
		);

		let mountain_config = self.GetMountainConfiguration().await?;

		let is_valid = !mountain_config.is_null();

		let status = ConfigurationStatus {
			configuration_keys:match mountain_config.as_object() {
				Some(obj) => obj.keys().map(|k| k.clone()).collect(),

				None => Vec::new(),
			},

			is_valid,

			last_sync:M!(std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				|> Map(|Each| Each.as_millis() as u64)
				|> Default),
		};

		Ok(status)
	}

	/// Generate a machine ID from the platform serial or UUID, falling back to
	/// hostname plus millisecond timestamp.
	async fn GenerateMachineID(&self) -> Result<String, String> {
		// Platform-specific probes, then a hostname/timestamp fallback.
		#[cfg(target_os = "macos")]
		{
			use std::process::Command;

			// Get macOS serial number using system_profiler
			let result = M!(Command::new("system_profiler")
				.arg("SPHardwareDataType")
				.arg("-json")
				.output()
				|> Context("Failed to execute system_profiler"))?;

			if result.status.success() {
				let output_str = String::from_utf8_lossy(&result.stdout);

				match serde_json::from_str::<serde_json::Value>(&output_str) {
					Ok(json) => {
						match json["SPHardwareDataType"][0]["serial_number"]
							.as_str()
						{
							Some(serial) => {
								return Ok(format!("mac-{}", serial));
							},

							None => {},
						}
					},

					Err(_) => {},
				}
			}
		}

		#[cfg(target_os = "windows")]
		{
			use std::process::Command;

			// Get Windows machine ID using wmic
			let result = M!(Command::new("wmic")
				.arg("csproduct")
				.arg("get")
				.arg("UUID")
				.output()
				|> Context("Failed to execute wmic"))?;

			if result.status.success() {
				let output_str = String::from_utf8_lossy(&result.stdout);

				let lines:Vec<&str> = output_str.lines().collect();

				if lines.len() > 1 {
					let uuid = lines[1].trim();

					if !uuid.is_empty() {
						return Ok(format!("win-{}", uuid));
					}
				}
			}
		}

		#[cfg(target_os = "linux")]
		{
			use std::fs;

			// Try to read machine-id from /etc/machine-id
			match fs::read_to_string("/etc/machine-id") {
				Ok(content) => {
					let machine_id = content.trim();

					if !machine_id.is_empty() {
						return Ok(format!("linux-{}", machine_id));
					}
				},

				Err(_) => {},
			}

			// Fallback to /var/lib/dbus/machine-id
			match fs::read_to_string("/var/lib/dbus/machine-id") {
				Ok(content) => {
					let machine_id = content.trim();

					if !machine_id.is_empty() {
						return Ok(format!("linux-{}", machine_id));
					}
				},

				Err(_) => {},
			}
		}

		// Fallback: Generate a unique ID based on hostname and timestamp
		let hostname = M!(M!(hostname::get() |> Context("Failed to get hostname"))?
				|> Lossy);

		let timestamp = M!(std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			|> Map(|Each| Each.as_millis())
			|> Default);

		Ok(format!("fallback-{}-{}", hostname, timestamp))
	}

	/// Generate a session ID from a SHA-256 hash of timestamp, random sample
	/// and process id, truncated to 16 hex characters.
	async fn GenerateSessionID(&self) -> Result<String, String> {
		use std::time::{SystemTime, UNIX_EPOCH};

		// Hash timestamp, random sample and process id, then keep 16 hex chars.
		let random_part:u64 = rand::random();

		let timestamp = M!(SystemTime::now()
			.duration_since(UNIX_EPOCH)
			|> Map(|Each| Each.as_millis())
			|> Default);

		// Get process ID for additional uniqueness
		let process_id = std::process::id();

		// Create a hash-based session ID
		let session_data =
			format!("{}:{}:{}", timestamp, random_part, process_id);

		let mut hasher = sha2::Sha256::new();

		hasher.update(session_data.as_bytes());

		let result = hasher.finalize();

		// Convert to hex string and take first 16 characters. sha2 0.11
		// dropped the `LowerHex` impl from `Digest::finalize()`'s output
		// (now `hybrid_array::Array`); `hex::encode` produces the same
		// lowercase-hex string the old `format!("{:x}", ...)` emitted.
		let hex_string = hex::encode(result);

		let session_id = hex_string.chars().take(16).collect::<String>();

		dev_log!(
			"config",
			"[ConfigurationBridge] Generated session ID: {}",
			session_id
		);

		Ok(format!("session-{}", session_id))
	}
}

/// Configuration status structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationStatus {
	/// Whether the configuration value is non-null.
	pub is_valid:bool,

	/// Current UNIX timestamp in milliseconds.
	pub last_sync:u64,

	/// Top-level configuration key names.
	pub configuration_keys:Vec<String>,
}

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

/// Tauri command to get configuration data for Wind frontend
///
/// # Errors
/// Returns a string error when the runtime is absent or reading Mountain's
/// configuration fails.
#[tauri::command]
pub async fn get_configuration_data(
	app_handle:tauri::AppHandle,
) -> Result<serde_json::Value, String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: get_configuration_data"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			let bridge = ConfigurationBridge::new(runtime.inner().clone());

			// Get Mountain's current configuration
			let mountain_config = bridge.GetMountainConfiguration().await?;

			// Shape the configuration for the Wind frontend
			let config_data = serde_json::json!({
				"application": mountain_config.clone(),
				"profile": mountain_config.clone(),
				"workspace": mountain_config.clone()
			});

			dev_log!(
				"config",
				"[ConfigurationBridge] Configuration data retrieved \
				 successfully"
			);

			Ok(config_data)
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}

/// Tauri command to save configuration data from Wind frontend
///
/// # Errors
/// Returns a string error when the runtime is absent, validation rejects the
/// payload or a provider write fails.
#[tauri::command]
pub async fn save_configuration_data(
	app_handle:tauri::AppHandle,

	config_data:serde_json::Value,
) -> Result<(), String> {
	dev_log!(
		"config",
		"[ConfigurationBridge] Tauri command: save_configuration_data"
	);

	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(runtime) => {
			let bridge = ConfigurationBridge::new(runtime.inner().clone());

			// Update Mountain configuration with the new data
			bridge.UpdateMountainConfiguration(config_data).await?;

			dev_log!(
				"config",
				"[ConfigurationBridge] Configuration data saved successfully"
			);

			Ok(())
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}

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
			let bridge = ConfigurationBridge::new(runtime.inner().clone());

			bridge
				.SynchronizeConfiguration()
				.await
				.map(|_| serde_json::json!({ "status": "success" }))
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}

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
			let bridge = ConfigurationBridge::new(runtime.inner().clone());

			bridge.GetConfigurationStatus().await.map(|status| {
				serde_json::to_value(status).unwrap_or(serde_json::Value::Null)
			})
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}
