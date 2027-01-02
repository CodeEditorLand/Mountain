//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::SignatureMetadataOf: reads signature-help trigger and retrigger characters

/// Reads signature-help trigger and retrigger characters.
pub(crate) fn Fn(Options: &Value) -> (Vec<Value>, Vec<Value>) {
	let Candidate = ArgumentAt::Fn(Options, 2)
		.or_else(|| Options.get("metadata"))
		.or_else(|| {
			if Options.get("triggerCharacters").is_some()
				|| Options.get("retriggerCharacters").is_some()
			{
				Some(Options)
			} else {
				None
			}
		});

	match Candidate {
		Some(Value::Array(_)) => (StringsOf::Fn(Candidate), Vec::new()),

		Some(Value::Object(Object)) => {
			(
				StringsOf::Fn(Object.get("triggerCharacters")),
				StringsOf::Fn(Object.get("retriggerCharacters")),
			)
		},

		_ => (Vec::new(), Vec::new()),
	}
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::Parsing::{ArgumentAt, StringsOf};
