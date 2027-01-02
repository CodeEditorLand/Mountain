//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::GlobalExtendedLegend: builds the process-wide extended legend: canonical names first, then every custom semantic-token type/modifier contributed by providers

/// Builds the process-wide extended legend: canonical names first, then every
/// custom semantic-token type/modifier contributed by any registered provider
/// (providers ordered by handle). Using one global legend keeps every reply's
/// `_legend` and the aggregate `RegistrationMetadata.legend` index-compatible.
pub(crate) fn Fn(Environment: &MountainEnvironment) -> Value {
	let Canonical = CanonicalLegend::Fn();

	let mut Types = LegendStrings::Fn(&Canonical, "tokenTypes");

	let mut Modifiers = LegendStrings::Fn(&Canonical, "tokenModifiers");

	let mut Providers: Vec<(u32, ProviderRegistrationDTO)> = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.into_iter()
		.collect();

	Providers.sort_by_key(|(Handle, _)| *Handle);

	for (_, DTO) in Providers {
		if !matches!(
			&DTO.ProviderType,
			ProviderType::DTOProviderType::SemanticTokens
				| ProviderType::DTOProviderType::DocumentRangeSemanticTokens
		) {
			continue;
		}

		let Some(Legend) = OptionsOf::Fn(&DTO).and_then(LegendOf) else {
			continue;
		};

		for Name in LegendStrings::Fn(&Legend, "tokenTypes") {
			if !Types.iter().any(|Known| Known.as_str() == Name.as_str()) {
				Types.push(Name);
			}
		}

		for Name in LegendStrings::Fn(&Legend, "tokenModifiers") {
			if !Modifiers.iter().any(|Known| Known.as_str() == Name.as_str()) {
				Modifiers.push(Name);
			}
		}
	}

	json!({
		"tokenModifiers": Modifiers,
		"tokenTypes": Types,
	})
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::{
	super::{CanonicalLegend, LegendStrings, OptionsOf},
	LegendOf::Fn as LegendOf,
};
