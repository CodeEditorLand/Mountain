//! # LibraryMountain::Environment::ConfigurationProvider::GetValue: cache read
//!
//! ## Contract
//!
//! - `GetConfigurationValue(<Environment>, <Section>, <Overrides>) ->
//!   Result<Value, Error_Common::Enum>`: reads the pre-merged
//!   `GlobalConfiguration` cache with no disk I/O; `None` returns the whole
//!   object, `Some("a.b.c")` walks nested keys.
//! - `MUST` overlay matching `[<language>]` block values when
//!   `OverrideIdentifier` is set.
//! - Missing intermediate or leaf keys yield `Value::Null` and log a warning
//!   (mechanism: `match` returning `Ok(Value::Null)`), not an error.
//!
//! ## Limits
//!
//! - Does not read or refresh settings files; freshness depends on `Loading`.
//! - A language block only overrides the exact top-level key of the requested
//!   section; a missing nested remainder falls back to the base value.

use Common::{
	Configuration::DTO::{Overrides, Overrides::Struct},
	Error::Common as Error_Common,
};

use serde_json::Value;

use crate::dev_log;

/// Retrieves a configuration value from the cached, merged configuration.
/// When `overrides.OverrideIdentifier` is set, language-scoped values
/// from `[<language>]` blocks in settings.json take precedence over base
/// values. Missing keys yield `Value::Null` and log a warning.
pub(super) async fn GetConfigurationValue(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	section:Option<String>,

	overrides:Overrides::Struct,
) -> Result<Value, Error_Common::Enum> {

	dev_log!(
		"config",

		"[ConfigurationProvider] Getting configuration for section: {:?} \
		 (language: {:?})",
		section,

		overrides.OverrideIdentifier
	);

	let configuration_guard =
		Environment.ApplicationState.Configuration.GlobalConfiguration.lock();

	// Base value from merged config.
	let base_value = match section.as_deref() {
		None => (*configuration_guard).clone(),

		Some(section_path) => {
			let mut current = &*configuration_guard;

			for key in section_path.split('.') {
				current = M!(Take_Some_Or(current.get(key), value, {
					dev_log!(
						"config",

						"warn: [ConfigurationProvider] Configuration section \
						 '{}' not found in path: {:?}",
						key,

						section_path
					);

					return Store::Discard::Ack_With::<Error_Common::Enum>(
						Store::Discard::Reason::New(
							"Environment:ConfigurationProvider:GetValue",
						),
					);
				}));
			}

			current.clone()
		},
	};

	// If a language override is requested, check for `[<language>]` blocks in
	// the merged config and overlay any matching keys on top of the base value.
	// VS Code uses `[rust]`, `[typescript]`, etc. as top-level keys.
	let configuration_value = match overrides.OverrideIdentifier {
		Some(ref lang_id) => {
			let lang_block_key = format!("[{}]", lang_id.as_str());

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

							match lang_block.get(
								section_path
									.split('.')
									.next()
									.unwrap_or(section_path),
							) {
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
