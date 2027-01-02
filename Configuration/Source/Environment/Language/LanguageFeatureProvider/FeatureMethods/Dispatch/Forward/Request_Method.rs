//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Forward::Request_Method: resolves the matching provider and invokes `Method` with `[handle, Parameters...]`

/// Resolves the matching provider and invokes `Method` with
/// `[handle, Parameters...]`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider: ProviderType::DTOProviderType,

	Document_URI: &Url,

	Method: &str,

	Parameters: Vec<Value>,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
	let provider = super::super::super::super::super::ProviderLookup::Lookup::GetMatchingProvider::Fn(
		Environment,

		Document_URI,

		Provider,
	)
	.await?;

	match provider {
		Some(registration) => {
			Request_Registration::Fn(
				Environment,
				&registration,
				Method,
				Parameters,
			)
			.await
		},

		None => {
			#[cfg(feature = "ReactorProviders")]
			crate::Environment::Language::ReactorProviders::Proactor::Runtime::Runtime::Shared()
				.MissingProvider(Provider)?;

			Ok(None)
		},
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use url::Url;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;
use super::Request_Registration;
