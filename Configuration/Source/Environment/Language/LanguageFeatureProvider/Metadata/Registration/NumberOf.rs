//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::NumberOf: parses a JSON number (or numeric string) as `u64`

/// Parses a JSON number (or numeric string) as `u64`.
pub(crate) fn Fn(Value: &Value) -> Option<u64> {
	Value
		.as_u64()
		.or_else(|| Value.as_i64().map(|Number| Number.max(0) as u64))
		.or_else(|| Value.as_str().and_then(|Text| Text.parse::<u64>().ok()))
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
