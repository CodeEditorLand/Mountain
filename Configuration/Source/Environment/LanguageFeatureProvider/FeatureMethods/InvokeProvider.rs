//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::InvokeProvider: provider invocation over reverse-RPC
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Registration>, <Arguments>) -> Result<Value,
//!   Error_Common::Enum>`: builds `$provide{ProviderType}` and forwards
//!   `Arguments` to the registration's sidecar through `ForwardCancellable`; a
//!   non-empty string at argument index 3 becomes the renderer request id.
//! - `ForwardCancellable(<SideCarIdentifier>, <Method>, <Arguments>,
//!   <Cancellations>, <RequestIdentifier>) -> Result<Value,
//!   Error_Common::Enum>`: spawns the cancellable send with a 5 s timeout,
//!   registers the cancel sender under the request id when present and removes
//!   it when the forward finishes; dropping the future flips the watch signal
//!   through `CancelOnDrop`.
//! - Refuses a cancelled request, a Vine error and a task join error with
//!   `Error_Common::Enum::IPCError` (mechanism: `match` on the task outcome).
//!
//! ## Limits
//!
//! - Does not validate the reply; the side-car JSON value is returned as-is.
//! - Dropping the future before completion leaves the request-id entry in
//!   `Cancellations`; `CancelOperation` delivery is not guaranteed before the
//!   peer completes.

use std::sync::Arc;

use Common::Error::Common as Error_Common;
use serde_json::{Value, json};
use tokio::sync::watch;
use Vine::{Client::SendRequest::Cancellable, Error::VineError};
use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	dev_log,
};

/// Per-forward timeout in milliseconds.
const ForwardTimeoutMilliseconds:u64 = 5000;

/// Invokes the registration's provider with `$provide{ProviderType}`.
///
/// # Errors
///
/// Propagates the `ForwardCancellable` error as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	registration:&ProviderRegistrationDTO,

	arguments:Vec<Value>,
) -> Result<Value, Error_Common::Enum> {
	let rpc_method =
		format!("$provide{}", registration.ProviderType.to_string());

	// Extract renderer-supplied requestID from the fourth argument if present.
	let RequestIdentifier = arguments
		.get(3)
		.and_then(|v| v.as_str())
		.filter(|s| !s.is_empty())
		.map(String::from);

	let Cancellations = Environment
		.ApplicationState
		.Feature
		.LanguageProviderCancellations
		.clone();

	ForwardCancellable(
		registration.SideCarIdentifier.clone(),
		rpc_method,
		json!(arguments),
		Cancellations,
		RequestIdentifier,
	)
	.await
}

/// Flips the watch signal on drop unless disarmed, so a dropped forward
/// future still cancels the in-flight side-car request.
struct CancelOnDrop {
	/// Watch sender whose `true` value cancels the forward.
	Sender:watch::Sender<bool>,

	/// Whether drop should send the cancel signal.
	Armed:bool,
}

impl Drop for CancelOnDrop {
	/// Sends the cancel signal when the guard is still armed.
	fn drop(&mut self) {
		if self.Armed {
			let _ = self.Sender.send(true);
		}
	}
}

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
pub(crate) async fn ForwardCancellable(
	SideCarIdentifier:String,

	Method:String,

	Arguments:Value,

	Cancellations:Arc<BBTreeMap<String, watch::Sender<bool>>>,

	RequestIdentifier:Option<String>,
) -> Result<Value, Error_Common::Enum> {
	let (CancelSender, CancelReceiver) = watch::channel(false);

	// If the renderer provided a request identifier, register the sender
	// so that `language:cancelRequest` can trigger cancellation externally.
	match RequestIdentifier {
		Some(ref ID) => {
			let _ = Cancellations.insert(ID.clone(), CancelSender.clone());
		},

		None => {},
	}

	let MethodForLog = Method.clone();

	let SideCarForLog = SideCarIdentifier.clone();

	let ForwardTask = tokio::spawn(async move {
		Cancellable::Fn(
			&SideCarIdentifier,
			Method,
			Arguments,
			ForwardTimeoutMilliseconds,
			CancelReceiver,
		)
		.await
	});

	let mut Guard = CancelOnDrop { Armed:true, Sender:CancelSender };

	let Outcome = ForwardTask.await;

	Guard.Armed = false;

	// Remove the cancellation entry now that the forward has finished.
	match RequestIdentifier {
		Some(ref ID) => {
			Cancellations.remove(ID);
		},

		None => {},
	}

	match Outcome {
		Ok(Ok(Response)) => Ok(Response),

		Ok(Err(VineError::RequestCanceled {
			SideCarIdentifier,
			MethodName,
		})) => {
			Err(Error_Common::Enum::IPCError {
				Description:format!(
					"request canceled: {}::{}",
					SideCarIdentifier, MethodName
				),
			})
		},

		Ok(Err(Error)) => {
			Err(Error_Common::Enum::IPCError { Description:Error.to_string() })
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

			Err(Error_Common::Enum::IPCError {
				Description:format!("forward task join error: {}", JoinError),
			})
		},
	}
}
