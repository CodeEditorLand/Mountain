//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::GetValue::GetConfigurationValue: fn

use Common::{
	Configuration::DTO::{Overrides, Overrides::Struct},
	Error::Common as Error_Common,
};
use serde_json::Value;
use crate::dev_log;
use super::LookupDotted;

/// Retrieves a configuration value from the cached, merged configuration.
/// When `overrides.OverrideIdentifier` is set, language-scoped values
/// from `[<language>]` blocks in settings.json take precedence over base
/// values. Missing keys yield `Value::Null` and log a warning.
pub(in crate::Environment::Workspace::ConfigurationProvider) async fn Fn(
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

	// Shared read helper: base cache + workspaceFolder layer for this
	// resource + the in-memory `Memory` layer (which wins over disk scopes).
	let effective_root = super::Loading::EffectiveConfigurationForRead(
		Environment,
		overrides.Resource.as_ref(),
	)
	.await?;

	// Base value from the effective merged configuration. A missing base key
	// yields `Null` here and may still be supplied by a `[<language>]` block
	// below (a language override written without a base value must round-trip).
	let base_value = match section.as_deref() {
		None => effective_root.clone(),

		Some(section_path) => {
			LookupDotted::Fn(&effective_root, section_path)
				.cloned()
				.unwrap_or(Value::Null)
		},
	};

	// If a language override is requested, collect every `[<language>]` or
	// `[a][b]` block in the effective config naming the identifier and overlay
	// matching values on top of the base value. VS Code uses `[rust]`,
	// `[typescript]`, `[typescript][javascript]`, etc. as top-level keys.
	let configuration_value = match overrides.OverrideIdentifier {
		Some(ref lang_id) => {
			let language_layer = super::Loading::LanguageLayerFor(
				&effective_root,
				lang_id.as_str(),
			);

			match section.as_deref() {
				None => {
					// Return the whole merged config with every matching
					// language block deep-merged on top.
					let mut merged = base_value;

					if let Some(base_map) = merged.as_object_mut() {
						super::Loading::MergeSettingsTrees(
							base_map,
							&language_layer,
						);
					}

					merged
				},

				Some(section_path) => {
					let lang_root = Value::Object(language_layer);

					match LookupDotted::Fn(&lang_root, section_path) {
						Some(lang_value) => {
							let mut merged = base_value;

							super::Loading::MergeValues(
								&mut merged,
								lang_value.clone(),
							);

							merged
						},

						None => base_value,
					}
				},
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
