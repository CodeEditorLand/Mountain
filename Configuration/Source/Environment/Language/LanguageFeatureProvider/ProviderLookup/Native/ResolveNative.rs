//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Native::ResolveNative: resolves a `ProviderType` and replays its `Native` handler when the resolved row is `Native`

/// Resolves a `ProviderType` and replays its `Native` handler when the
/// resolved row is `Native`.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(
	feature_type: ProviderType::DTOProviderType,

	Args: &str,
) -> Option<Result<String, String>> {
	let Row = ResolveFeature(feature_type)?;

	(Row.Body.Provider == "Native").then(|| {
		crate::Surface::Projection::Contract::Registry::Native(
			Row.Body.Member.as_str(),
			Args,
		)
	})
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
use super::{
	super::Resolution::ResolveFeature::Fn as ResolveFeature,
	Native::Fn as Native,
};
