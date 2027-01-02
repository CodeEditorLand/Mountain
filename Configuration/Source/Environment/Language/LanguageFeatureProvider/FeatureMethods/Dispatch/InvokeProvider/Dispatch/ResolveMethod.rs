//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::Dispatch::ResolveMethod: resolves the single vanilla provider method for a registration kind

/// Resolves the single vanilla provider method for a registration kind.
///
/// # Errors
///
/// Returns `IPCError` for a hierarchy provider kind that has no single
/// vanilla method; callers must use `Forward::Request_Method` with the exact
/// direction-specific method instead.
pub(crate) fn Fn(
	ProviderKind: ProviderType::DTOProviderType,
) -> Result<String, Error_Common::ErrorCommon> {
	#[cfg(feature = "Surface_Generated")]
	if let Some(Method) = crate::Generated::Provide_Method(ProviderKind) {
		return Ok(Method.to_string());
	}

	if let Some(Method) = FallbackMethod(ProviderKind) {
		return Ok(Method.to_string());
	}

	Err(Error_Common::ErrorCommon::IPCError {
		Description: format!(
			"{:?} provider has no single vanilla ExtHostLanguageFeatures \
			 method",
			ProviderKind
		),
	})
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use tokio::sync::watch;
use Vine::{
	Client::Dispatch::SendRequest::Cancellable,
	Error::VineError::ErrorVineError as VineError,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
	dev_log,
};
use super::FallbackMethod::Fn as FallbackMethod;
