//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Forward::Request_With_Handle: resolves the matching provider and invokes it with `[handle, Parameters...]`, returning the resolved handle alongside the reply

/// Resolves the matching provider and invokes it with `[handle,
/// Parameters...]`, returning the resolved handle alongside the reply.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider: ProviderType::DTOProviderType,

	Document_URI: &Url,

	Parameters: Vec<Value>,
) -> Result<(Option<u32>, Option<Value>), Error_Common::ErrorCommon> {
	let provider = super::super::super::super::super::ProviderLookup::Lookup::GetMatchingProvider::Fn(
		Environment,

		Document_URI,

		Provider,
	)
	.await?;

	match provider {
		Some(registration) => {
			let Handle = registration.Handle;

			let mut Args: Vec<Value> = Vec::with_capacity(1 + Parameters.len());

			Args.push(json!(Handle));

			Args.extend(Parameters);

			let response = super::super::InvokeProvider::Dispatch::Fn::Fn(
				Environment,
				&registration,
				Args,
			)
			.await?;

			Ok((
				Some(Handle),
				match response.is_null() {
					true => None,

					false => Some(response),
				},
			))
		},

		None => {
			#[cfg(feature = "ReactorProviders")]
			crate::Environment::Language::ReactorProviders::Proactor::Runtime::Runtime::Shared()
				.MissingProvider(Provider)?;

			Ok((None, None))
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
