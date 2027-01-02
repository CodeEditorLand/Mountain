//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::MetadataObjectOf: reads an object-shaped metadata argument at index 2 or `metadata`

/// Reads an object-shaped metadata argument at index 2 or `metadata`.
pub(crate) fn Fn(Options: &Value) -> Option<&serde_json::Map<String, Value>> {
	ArgumentAt::Fn(Options, 2)
		.and_then(Value::as_object)
		.or_else(|| Options.get("metadata").and_then(Value::as_object))
		.or_else(|| {
			if Options.is_object() && ArgumentsOf::Fn(Options).is_none() {
				Options.as_object()
			} else {
				None
			}
		})
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::{ArgumentAt, ArgumentsOf};
