//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::TriggerCharactersOf: reads the completion/on-type trigger-character array

/// Reads the completion/on-type trigger-character array.
pub(crate) fn Fn(Options: &Value) -> Vec<Value> {
	StringsOf::Fn(ArgumentAt::Fn(Options, 2).or_else(|| {
		Options
			.get("triggerCharacters")
			.or_else(|| Options.get("autoFormatTriggerCharacters"))
			.or_else(|| {
				Options
					.get("metadata")
					.and_then(|Metadata| Metadata.get("triggerCharacters"))
			})
	}))
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::Parsing::{ArgumentAt, StringsOf};
