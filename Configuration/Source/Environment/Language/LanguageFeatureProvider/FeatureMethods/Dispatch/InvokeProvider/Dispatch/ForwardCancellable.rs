//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::Dispatch::ForwardCancellable: sends `Method` to `SideCarIdentifier` on a detached task wired to a cancel-on-drop guard

/// Sends `Method` to `SideCarIdentifier` on a detached task wired to a
/// cancel-on-drop guard; dropping the returned future delivers
/// `CocoonService.CancelOperation` for the allocated wire request id.
///
/// When `RequestIdentifier` is `Some`, the cancel sender is also stored in
/// `Cancellations` so that `language:cancelRequest` can flip it externally
/// before the future is dropped.
///
/// # Errors
///
/// Returns `Error_Common::Enum::IPCError` when the request is cancelled, Vine
/// returns an error or the spawned task cannot be joined.
pub(crate) async fn Fn(
	SideCarIdentifier: String,

	Method: String,

	Arguments: Value,

	#[cfg(not(feature = "ReactorProviders"))] Cancellations: Arc<
		BBTreeMap<String, watch::Sender<bool>>,
	>,

	#[cfg(feature = "ReactorProviders")]
	Cancellations:crate::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Handle::Handle,

	RequestIdentifier: Option<String>,
) -> Result<Value, Error_Common::ErrorCommon> {
	let (CancelSender, CancelReceiver) = watch::channel(false);

	// If the renderer provided a request identifier, register the sender
	// so that `language:cancelRequest` can trigger cancellation externally.
	match RequestIdentifier {
		Some(ref ID) => {
			#[cfg(not(feature = "ReactorProviders"))]
			let _ = Cancellations.insert(ID.clone(), CancelSender.clone());

			#[cfg(feature = "ReactorProviders")]
			Cancellations.Register(ID.clone(), CancelSender.clone()).await;
		},

		None => {},
	}

	let MethodForLog = Method.clone();

	let SideCarForLog = SideCarIdentifier.clone();

	let mut Guard = CancelOnDrop { Armed: true, Sender: CancelSender };

	let Outcome = Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			Cancellable::Fn(
				&SideCarIdentifier,
				Method,
				Arguments,
				ForwardTimeoutMilliseconds,
				CancelReceiver,
			)
			.await
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime")
	.await;

	Guard.Armed = false;

	// Remove the cancellation entry now that the forward has finished.
	match RequestIdentifier {
		Some(ref ID) => {
			#[cfg(not(feature = "ReactorProviders"))]
			Cancellations.remove(ID);

			#[cfg(feature = "ReactorProviders")]
			let _ = Cancellations.Take(ID.clone()).await;
		},

		None => {},
	}

	match Outcome {
		Ok(Ok(Response)) => Ok(Response),

		Ok(Err(VineError::RequestCanceled {
			SideCarIdentifier,
			MethodName,
		})) => {
			Err(Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"request canceled: {}::{}",
					SideCarIdentifier, MethodName
				),
			})
		},

		Ok(Err(Error)) => {
			Err(Error_Common::ErrorCommon::IPCError {
				Description: Error.to_string(),
			})
		},

		Err(JoinError) => {
			dev_log!(
				"grpc",
				"warn: [InvokeProvider] forward task for '{}::{}' failed to \
				 join: {}",
				SideCarForLog,
				MethodForLog,
				JoinError
			);

			Err(Error_Common::ErrorCommon::IPCError {
				Description: format!("forward task join error: {}", JoinError),
			})
		},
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
use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
	dev_log,
};
use super::super::State::{
	CancelOnDrop::StateCancelOnDrop as CancelOnDrop,
	ForwardTimeoutMilliseconds::Const as ForwardTimeoutMilliseconds,
};
