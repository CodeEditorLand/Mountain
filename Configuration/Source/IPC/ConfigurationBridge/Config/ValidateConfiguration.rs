//! # LibraryMountain::IPC::ConfigurationBridge::Config::ValidateConfiguration: validate configuration data

impl IPCConfigurationBridge {
	/// Validate configuration data
	///
	/// Returns `false` unless `config` is a JSON object with non-empty keys and
	/// values that satisfy the per-key type and range checks.
	pub(in crate::IPC::ConfigurationBridge) fn ValidateConfiguration(
		&self,

		config: &serde_json::Value,
	) -> bool {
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
}

use super::*;
