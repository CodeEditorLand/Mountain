//! # Mountain::Environment::ConfigurationProvider::GetValue
//!
//! ## What this is
//!
//! `GetConfigurationValue` for `MountainEnvironment`: reads the pre-merged
//! `GlobalConfiguration` cache with no disk I/O; `None` returns the whole
//! object, `Some("a.b.c")` walks nested keys; a matching `[<language>]` block
//! overlays language-scoped values when `OverrideIdentifier` is set.
//!
//! ## What it refuses
//!
//! - Missing intermediate/leaf keys: `Value::Null` (not an error), matching VS
//!   Code's `undefined`.

use CommonLibrary::{
	Configuration::DTO::{Overrides, Overrides::Struct},
	Error::Common,
};
use serde_json::Value;

use crate::dev_log;

/// Retrieves a configuration value from the cached, merged configuration.
/// When `overrides.OverrideIdentifier` is set, language-scoped values
/// from `[<language>]` blocks in settings.json take precedence over base
/// values.
pub(super) async fn get_configuration_value(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	section:Option<String>,

	overrides:Overrides::Struct,
) -> Result<Value, Common::Enum> {
	dev_log!(
		"config",
		"[ConfigurationProvider] Getting configuration for section: {:?} \
		 (language: {:?})",
		section,
		overrides.OverrideIdentifier
	);

	let configuration_guard =
		environment.ApplicationState.Configuration.GlobalConfiguration.lock();

	// Base value from merged config.
	let base_value = match section.as_deref() {
		None => (*configuration_guard).clone(),

		Some(section_path) => {
			let mut current = &*configuration_guard;

			for key in section_path.split('.') {
				current = match current.get(key) {
					Some(value) => value,

					None => {
						dev_log!(
							"config",
							"warn: [ConfigurationProvider] Configuration \
							 section '{}' not found in path: {:?}",
							key,
							section_path
						);

						return Ok(Value::Null);
					},
				};
			}

			current.clone()
		},
	};

	// If a language override is requested, check for `[<language>]` blocks in
	// the merged config and overlay any matching keys on top of the base value.
	// VS Code uses `[rust]`, `[typescript]`, etc. as top-level keys.
	let configuration_value = match overrides.OverrideIdentifier {
		Some(ref lang_id) => {
			let lang = lang_id.as_str();

			let lang_block_key = format!("[{}]", lang);

			match configuration_guard
				.get(&lang_block_key)
				.and_then(|v| v.as_object())
			{
				Some(lang_block) => {
					match section.as_deref() {
						None => {
							// Return the whole merged config with language
							// block applied.
							let mut merged = match base_value.as_object() {
								Some(obj) => obj.clone(),

								None => {
									return Ok(base_value);
								},
							};

							for (k, v) in lang_block {
								merged.insert(k.clone(), v.clone());
							}

							Value::Object(merged)
						},

						Some(section_path) => {
							// Check if the language block overrides this
							// specific section key.
							let top_key = section_path
								.split('.')
								.next()
								.unwrap_or(section_path);

							match lang_block.get(top_key) {
								Some(lang_value) => {
									let remainder:Vec<&str> = section_path
										.splitn(2, '.')
										.skip(1)
										.collect();

									if remainder.is_empty() {
										lang_value.clone()
									} else {
										let mut cur = lang_value;

										for k in remainder[0].split('.') {
											match cur.get(k) {
												Some(v) => cur = v,

												None => return Ok(base_value),
											}
										}

										cur.clone()
									}
								},

								None => base_value,
							}
						},
					}
				},

				None => base_value,
			}
		},

		None => base_value,
	};

	// Validate that the configuration value exists
	if configuration_value.is_null() {
		dev_log!(
			"config",
			"warn: [ConfigurationProvider] Configuration section not found: \
			 {:?}",
			section
		);
	}

	Ok(configuration_value)
}
