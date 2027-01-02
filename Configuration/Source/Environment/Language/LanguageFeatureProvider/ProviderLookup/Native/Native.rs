//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Native::Native: replays a generated `Native` handler keyed by `(Surface, Args)`

/// Replays a generated `Native` handler keyed by `(Surface, Args)`.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface: &str, Args: &str) -> Result<String, String> {
	crate::Surface::Projection::Contract::Registry::Native(Surface, Args)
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
use self::Fn as Native;
