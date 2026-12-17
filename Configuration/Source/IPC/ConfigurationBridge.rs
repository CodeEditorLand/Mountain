//! # Mountain::IPC::ConfigurationBridge
//!
//! ## What this is
//!
//! Bidirectional configuration sync between Mountain and Wind: translates
//! Mountain's internal config to `WindDesktopConfiguration` via
//! `WindServiceAdapter::convert_to_wind_configuration`, accepts Wind updates
//! (last-write-wins with validation), generates machine/session ids and backs
//! the `mountain_get_wind_desktop_configuration`,
//! `mountain_update_configuration_from_wind`, `mountain_synchronize_configuration`
//! and `mountain_get_configuration_status` commands plus
//! `get_configuration_data`/`save_configuration_data`.
//!
//! ## What it refuses
//!
//! - Invalid configuration (empty keys, bad types/ranges): rejected entirely
//!   with validation errors; conversion failures fall back to defaults.

use std::sync::Arc;

use CommonLibrary::{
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
	pub async fn get_wind_desktop_configuration(
		&self,
	) -> Result<WindDesktopConfiguration, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Getting Wind desktop configuration"
		);

		// Get the current Mountain configuration
		let mountain_config = self.get_mountain_configuration().await?;

		// Convert to Wind format using the service adapter
		let service_adapter = WindServiceAdapter::new(self.runtime.clone());

		let wind_config = service_adapter
			.convert_to_wind_configuration(mountain_config)
			.await?;

		dev_log!("config", "[ConfigurationBridge] Wind configuration ready");

		Ok(wind_config)
	}

	/// Update configuration from Wind frontend
	pub async fn update_configuration_from_wind(
		&self,

		wind_config:WindDesktopConfiguration,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Updating configuration from Wind"
		);

		// Convert Wind configuration to Mountain format
		let mountain_config =
			self.convert_to_mountain_configuration(wind_config).await?;

		// Update Mountain's configuration system
		self.update_mountain_configuration(mountain_config).await?;

		dev_log!(
			"config",
			"[ConfigurationBridge] Configuration updated successfully"
		);

		Ok(())
	}

	/// Get Mountain's current configuration
	async fn get_mountain_configuration(
		&self,
	) -> Result<serde_json::Value, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Getting Mountain configuration"
		);

		let config_provider:Arc<dyn Configuration::Provider::Trait> =
			self.runtime.Environment.Require();

		let config = config_provider
			.GetConfigurationValue(None, Overrides::Struct::default())
			.await
			.map_err(|e| {
				format!("Failed to get Mountain configuration: {}", e)
			})?;

		Ok(config)
	}

	/// Update Mountain's configuration
	async fn update_mountain_configuration(
		&self,

		config:serde_json::Value,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Updating Mountain configuration"
		);

		// Validate configuration before updating
		if !self.validate_configuration(&config) {
			return Err("Invalid configuration data".to_string());
		}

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
	fn validate_configuration(&self, config:&serde_json::Value) -> bool {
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
	async fn convert_to_mountain_configuration(
		&self,

		wind_config:WindDesktopConfiguration,
	) -> Result<serde_json::Value, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Converting Wind config to Mountain format"
		);

		let machine_id = self.generate_machine_id().await.unwrap_or_else(|e| {
			dev_log!(
				"config",
				"warn: [ConfigurationBridge] Failed to generate machine ID: {}",
				e
			);

			"wind-machine-fallback".to_string()
		});

		let session_id = self.generate_session_id().await.unwrap_or_else(|e| {
			dev_log!(
				"config",
				"warn: [ConfigurationBridge] Failed to generate session ID: {}",
				e
			);

			"wind-session-fallback".to_string()
		});

		let mountain_config = serde_json::json!({
			"window_id": wind_config.window_id.to_string(),
			"machine_id": machine_id,
			"session_id": session_id,
			"log_level": wind_config.log_level,
			"app_root": wind_config.app_root,
			"user_data_dir": wind_config.user_data_path,
			"tmp_dir": wind_config.temp_path,
			"platform": wind_config.platform,
			"arch": wind_config.arch,
			"zoom_level": wind_config.zoom_level.unwrap_or(0.0),
			"backup_path": M!(wind_config.backup_path |> Default),
			"home_dir": wind_config.profiles.home,
			"is_packaged": wind_config.is_packaged,
		});

		Ok(mountain_config)
	}

	/// Synchronize configuration between Mountain and Wind
	pub async fn synchronize_configuration(&self) -> Result<(), String> {
		dev_log!("config", "[ConfigurationBridge] Synchronizing configuration");

		// Get Mountain's current configuration
		let mountain_config = self.get_mountain_configuration().await?;

		// Convert to Wind format
		let service_adapter = WindServiceAdapter::new(self.runtime.clone());

		let wind_config = service_adapter
			.convert_to_wind_configuration(mountain_config)
			.await?;

		// Send configuration to Wind via IPC
		self.send_configuration_to_wind(wind_config).await?;

		dev_log!("config", "[ConfigurationBridge] Configuration synchronized");

		Ok(())
	}

	/// Send configuration to Wind frontend via IPC
	async fn send_configuration_to_wind(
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
				let config_json =
					serde_json::to_value(config).map_err(|e| {
						format!("Failed to serialize configuration: {}", e)
					})?;

				ipc_server
					.send("configuration:update", config_json)
					.await
					.map_err(|e| {
						format!("Failed to send configuration to Wind: {}", e)
					})?;
			},

			None => {
				return Err("IPC Server not found".to_string());
			},
		}

		Ok(())
	}

	/// Handle configuration changes from Wind
	pub async fn WindConfigurationChange(
		&self,

		new_config:serde_json::Value,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Handling Wind configuration change"
		);

		// Parse Wind configuration
		let wind_config:WindDesktopConfiguration =
			serde_json::from_value(new_config).map_err(|e| {
				format!("Failed to parse Wind configuration: {}", e)
			})?;

		// Update Mountain configuration
		self.update_configuration_from_wind(wind_config).await?;

		dev_log!(
			"config",
			"[ConfigurationBridge] Wind configuration change handled"
		);

		Ok(())
	}

	/// Get configuration status
	pub async fn get_configuration_status(
		&self,
	) -> Result<ConfigurationStatus, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Getting configuration status"
		);

		let mountain_config = self.get_mountain_configuration().await?;

		let is_valid = !mountain_config.is_null();

		let status = ConfigurationStatus {
			is_valid,

			last_sync:M!(std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				|> Map(|Each| Each.as_millis() as u64)
				|> Default),

			configuration_keys:match mountain_config.as_object() {
				Some(obj) => obj.keys().map(|k| k.clone()).collect(),

				None => Vec::new(),
			},
		};

		Ok(status)
	}

	/// Generate unique machine ID using advanced Microsoft-inspired patterns
	async fn generate_machine_id(&self) -> Result<String, String> {
		// IMPLEMENTATION: Multi-platform machine ID generation
		#[cfg(target_os = "macos")]
		{
			use std::process::Command;

			// Get macOS serial number using system_profiler
			let result = Command::new("system_profiler")
				.arg("SPHardwareDataType")
				.arg("-json")
				.output()
				.map_err(|e| {
					format!("Failed to execute system_profiler: {}", e)
				})?;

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
			let result = Command::new("wmic")
				.arg("csproduct")
				.arg("get")
				.arg("UUID")
				.output()
				.map_err(|e| format!("Failed to execute wmic: {}", e))?;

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
		let hostname = hostname::get()
			.map_err(|e| format!("Failed to get hostname: {}", e))?
			.to_string_lossy()
			.to_string();

		let timestamp = M!(std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			|> Map(|Each| Each.as_millis())
			|> Default);

		Ok(format!("fallback-{}-{}", hostname, timestamp))
	}

	/// Generate unique session ID with Microsoft-inspired security patterns
	async fn generate_session_id(&self) -> Result<String, String> {
		use std::time::{SystemTime, UNIX_EPOCH};

		// IMPLEMENTATION: Secure session ID generation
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
	pub is_valid:bool,

	pub last_sync:u64,

	pub configuration_keys:Vec<String>,
}

/// Tauri command to get Wind desktop configuration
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

			bridge.get_wind_desktop_configuration().await
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}

/// Tauri command to get configuration data for Wind frontend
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
			let mountain_config = bridge.get_mountain_configuration().await?;

			// Convert to Wind format
			let config_data = serde_json::json!({
				"application": mountain_config.clone(),
				"workspace": mountain_config.clone(),
				"profile": mountain_config.clone()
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
			bridge.update_mountain_configuration(config_data).await?;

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
				.synchronize_configuration()
				.await
				.map(|_| serde_json::json!({ "status": "success" }))
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}

/// Tauri command to get configuration status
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

			bridge.get_configuration_status().await.map(|status| {
				serde_json::to_value(status).unwrap_or(serde_json::Value::Null)
			})
		},

		None => Err("ApplicationRunTime not found".to_string()),
	}
}
