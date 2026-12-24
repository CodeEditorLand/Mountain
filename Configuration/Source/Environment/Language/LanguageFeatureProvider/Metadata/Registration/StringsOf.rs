//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::StringsOf: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Reads a string array into a JSON array.
pub(in super::super) fn Fn(Value:Option<&Value>) -> Vec<Value> {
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
