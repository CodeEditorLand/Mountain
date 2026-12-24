//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::MetadataObjectOf: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::ArgumentAt;
use super::ArgumentsOf;

/// Reads an object-shaped metadata argument at index 2 or `metadata`.
pub(in super::super) fn Fn(Options:&Value) -> Option<&serde_json::Map<String, Value>> {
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
