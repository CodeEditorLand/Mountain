//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::GetValue::GetConfigurationValue: retrieves a configuration value from the cached, merged configuration

/// Retrieves a configuration value from the cached, merged configuration.
/// When `overrides.OverrideIdentifier` is set, language-scoped values
/// from `[<language>]` blocks in settings.json take precedence over base
/// values. Missing keys yield `Value::Null` and log a warning.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	section: Option<String>,

	overrides: Overrides::DTOOverrides,
) -> Result<Value, Error_Common::ErrorCommon> {
	dev_log!(
		"config",
		"[ConfigurationProvider] Getting configuration for section: {:?} \
		 (language: {:?})",
		section,
		overrides.OverrideIdentifier
	);

	// Shared read helper: base cache + workspaceFolder layer for this
	// resource + the in-memory `Memory` layer (which wins over disk scopes).
	let effective_root = super::super::Loading::EffectiveConfigurationForRead(
		Environment,
		overrides.Resource.as_ref(),
	)
	.await?;

	let configuration_value = super::super::Runtime::Get::Fn(
		&effective_root,
		section.as_deref(),
		overrides.OverrideIdentifier.as_deref(),
	);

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

use Common::{
	Configuration::DTO::{Overrides, Overrides::DTOOverrides},
	Error::Common as Error_Common,
};
use serde_json::Value;

use crate::dev_log;
