//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Forward::Request_Registration: invokes an already resolved registration under `Method` with `[handle, Parameters...]`

/// Invokes an already resolved registration under `Method` with `[handle,
/// Parameters...]`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Registration: &ProviderRegistrationDTO,

	Method: &str,

	Parameters: Vec<Value>,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
	let mut Args: Vec<Value> = Vec::with_capacity(1 + Parameters.len());

	Args.push(json!(Registration.Handle));

	Args.extend(Parameters);

	let response = super::super::InvokeProviderMethod::Fn(
		Environment,
		Registration,
		Method,
		Args,
	)
	.await?;

	Ok(match response.is_null() {
		true => None,

		false => Some(response),
	})
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use url::Url;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;
