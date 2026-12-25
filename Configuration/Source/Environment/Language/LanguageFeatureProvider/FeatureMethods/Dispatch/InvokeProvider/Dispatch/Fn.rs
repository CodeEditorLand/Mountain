//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::Dispatch::Fn: leaf

/// Invokes the registration's provider with its exact protocol method.
///
/// # Errors
///
/// Propagates the `ForwardCancellable` error as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	registration:&ProviderRegistrationDTO,

	arguments:Vec<Value>,
) -> Result<Value, Error_Common::Enum> {
	let rpc_method = ResolveMethod(registration.ProviderType)?;

	// Prefer the cancellation token forwarded from the `$provide*` wire as a
	// task-local, then fall back to the renderer-supplied request id at
	// argument index 3.
	let RequestIdentifier = ForwardRequestIdentifier
		.try_with(|Identifier| Identifier.clone())
		.ok()
		.flatten()
		.or_else(|| {
			arguments
				.get(3)
				.and_then(|v| v.as_str())
				.filter(|s| !s.is_empty())
				.map(String::from)
		});

	ForwardCancellable(
		registration.SideCarIdentifier.clone(),
		rpc_method,
		json!(arguments),
		Environment
			.ApplicationState
			.Feature
			.LanguageProviderCancellations
			.clone(),
		RequestIdentifier,
	)
	.await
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
	Error::VineError::Enum as VineError,
};
use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
	dev_log,
};
use super::{
	ForwardCancellable::Fn as ForwardCancellable,
	ResolveMethod::Fn as ResolveMethod,
};
