//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::LegendOf: reads the semantic-token legend from registration options

/// Reads the semantic-token legend from registration options.
pub(crate) fn Fn(Options: &Value) -> Option<Value> {
	let Candidate = ArgumentAt::Fn(Options, 2)
		.filter(|Value| {
			Value.get("tokenTypes").is_some()
				|| Value.get("tokenModifiers").is_some()
		})
		.or_else(|| {
			Options.get("legend").filter(|Value| {
				Value.get("tokenTypes").is_some()
					|| Value.get("tokenModifiers").is_some()
			})
		})
		.or_else(|| {
			if Options.get("tokenTypes").is_some()
				|| Options.get("tokenModifiers").is_some()
			{
				Some(Options)
			} else {
				None
			}
		})?;

	Some(Candidate.clone())
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::ArgumentAt;
