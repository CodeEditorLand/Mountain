//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Lookup::ProvideRawValue: forwards one provider request and returns the raw sidecar reply

/// Forwards one provider request and returns the raw sidecar reply.
///
/// The Wind IPC language-feature bridge uses this for provider kinds whose
/// extension-host reply is not shaped like the typed `Common::LanguageFeature`
/// DTOs: URI fields arrive as `$mid` URI components and completion results
/// arrive as the compressed suggest DTO. The raw reply is returned unchanged
/// so the renderer can revive URIs and inflate suggestions.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as
/// `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider: ProviderType::DTOProviderType,

	DocumentURI: &Url,

	Parameters: Vec<serde_json::Value>,
) -> Result<Option<serde_json::Value>, Error_Common::ErrorCommon> {
	super::super::super::Support::FeatureMethods::Forward::Request::Fn(
		Environment,
		Provider,
		DocumentURI,
		Parameters,
	)
	.await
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
