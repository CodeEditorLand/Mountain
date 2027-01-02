//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::StringsOf: reads a string array into a JSON array

/// Reads a string array into a JSON array.
pub(crate) fn Fn(Value: Option<&Value>) -> Vec<Value> {
	match Value {
		Some(Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(|Text| json!(Text)))
				.collect()
		},

		_ => Vec::new(),
	}
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
