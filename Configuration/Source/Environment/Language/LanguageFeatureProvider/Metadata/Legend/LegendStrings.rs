//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::LegendStrings: fn

/// Reads a string array field from a legend object.
pub(crate) fn Fn(Legend:&Value, Key:&str) -> Vec<String> {

	Legend
		.get(Key)
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

use std::collections::BTreeSet;

use serde_json::{Value, json};

use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
