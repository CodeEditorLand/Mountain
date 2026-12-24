//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::TriggerCharactersOf: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::Parsing::ArgumentAt;
use super::super::Parsing::StringsOf;

/// Reads the completion/on-type trigger-character array.
pub(in super::super) fn Fn(Options:&Value) -> Vec<Value> {
	let Candidate = ArgumentAt::Fn(Options, 2).or_else(|| {
		Options
			.get("triggerCharacters")
			.or_else(|| Options.get("autoFormatTriggerCharacters"))
			.or_else(|| {
				Options
					.get("metadata")
					.and_then(|Metadata| Metadata.get("triggerCharacters"))
			})
	});

	StringsOf::Fn(Candidate)
}
