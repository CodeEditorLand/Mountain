//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::SignatureMetadataOf: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::Parsing::ArgumentAt;
use super::super::Parsing::StringsOf;

/// Reads signature-help trigger and retrigger characters.
pub(in super::super) fn Fn(Options:&Value) -> (Vec<Value>, Vec<Value>) {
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
