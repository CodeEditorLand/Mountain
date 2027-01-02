//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::Dispatch::Fn: invokes the registration's provider with its exact protocol method

/// Invokes the registration's provider with its exact protocol method.
///
/// # Errors
///
/// Propagates the `ForwardCancellable` error as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	registration: &ProviderRegistrationDTO,

	arguments: Vec<Value>,
) -> Result<Value, Error_Common::ErrorCommon> {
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

	#[cfg(feature = "ReactorProviders")]
	{
		use crate::Environment::Language::ReactorProviders::Proactor::{
			Invocation::{Invocation, Invoker},
			Outcome::ProviderError,
			Runtime::Runtime,
		};

		let Invocation = Invocation {
			kind: registration.ProviderType,

			method: rpc_method.clone(),

			sidecar: registration.SideCarIdentifier.clone(),

			handle: registration.Handle,

			arguments: arguments.clone(),

			request_id: RequestIdentifier,
		};

		let OwnedEnvironment = Environment.clone();

		let Invoker: Invoker = Arc::new(move |Invocation: Invocation| {
			let Environment = OwnedEnvironment.clone();

			let SideCar = Invocation.sidecar.clone();

			let Method = Invocation.method.clone();

			let Arguments = json!(Invocation.arguments);

			let RequestID = Invocation.request_id.clone();

			let Cancellations = Environment
				.ApplicationState
				.Feature
				.LanguageProviderCancellations
				.clone();

			Box::pin(async move {
				ForwardCancellable(
					SideCar,
					Method,
					Arguments,
					Cancellations,
					RequestID,
				)
				.await
				.map_err(ProviderError::FromCommon)
			})
		});

		Runtime::Shared().Invoke(Invocation, Invoker).await.Into_Result()
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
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
use super::{
	ForwardCancellable::Fn as ForwardCancellable,
	ResolveMethod::Fn as ResolveMethod,
};
