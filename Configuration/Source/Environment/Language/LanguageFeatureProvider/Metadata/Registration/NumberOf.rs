//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::NumberOf: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Parses a JSON number (or numeric string) as `u64`.
pub(in super::super) fn Fn(Value:&Value) -> Option<u64> {
	Value
		.as_u64()
		.or_else(|| Value.as_i64().map(|Number| Number.max(0) as u64))
		.or_else(|| Value.as_str().and_then(|Text| Text.parse::<u64>().ok()))
}
