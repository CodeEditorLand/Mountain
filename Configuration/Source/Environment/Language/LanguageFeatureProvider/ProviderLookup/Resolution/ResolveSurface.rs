//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Resolution::ResolveSurface: resolves the VS Code surface for a `ProviderType` from the generated `ILanguageFeaturesService` map

/// Resolves the VS Code surface for a `ProviderType` from the generated
/// `ILanguageFeaturesService` map.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(feature_type: ProviderType::DTOProviderType) -> Option<&'static str> {
	crate::Generated::ILanguageFeaturesService(feature_type)
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use url::Url;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};
