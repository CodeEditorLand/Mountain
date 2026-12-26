//! # LibraryMountain::Environment::Language::ReactorProviders::Protocols: hooks for non-ProviderType provider protocols
//!
//! ## Contract
//!
//! - `Is_Protocol_Wire(wire)` is true when `wire` is `<protocol>$<method>` and
//!   the derived catalog lists that protocol with that exact method.
//! - `Authentication_Request(environment, method, arguments)` routes every
//!   `ExtHostAuthentication$*` request issued by the parent
//!   `AuthenticationProvider` through the shared
//!   `Proactor::Runtime::Invoke_Protocol`, using the existing
//!   `ForwardCancellable` forward as the invoker. The full wire is
//!   `ExtHostAuthentication$<method>`; the request keeps the existing 5 s
//!   `ForwardCancellable` timeout, the cancel-on-drop guard and the optional
//!   request-id registration in `LanguageProviderCancellations`.
//! - `Reverse_Request(environment, wire, parameters, timeout)` routes one
//!   protocol wire used by `LanguageModelProvider` through the shared proactor
//!   with the existing `Vine::Client::Dispatch::SendRequest` path as the
//!   invoker. A `Failed(Forward { description })` outcome maps back to the same
//!   `IPCError { Description: description }` the direct path produced.
//! - `Comments_Request(environment, wire, parameters, timeout)` does the same
//!   for the `ExtHostComments$*` request path, mapping a forward failure back
//!   to the same error text string the direct path produced.
//! - Every helper is only called from a `#[cfg(feature = "ReactorProviders")]`
//!   branch; the feature-off branch of each caller keeps the original direct
//!   `ProxyCocoon` / `SendRequest` implementation unchanged.
//!
//! ## Limits
//!
//! - Only request/response protocol wires are hooked. Fire-and-forget
//!   notifications
//!   (`ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens`, the
//!   `ExtHostComments$updateCommentThread*` / `$deleteCommentThread`
//!   notifications and `ExtHostChatProvider$acceptResponse*` pushes) stay on
//!   their existing notification paths.
//! - `AuthenticationProvider` builds its invocations without a renderer request
//!   id, so cancellation is cooperative on drop/timeout; a caller that has a
//!   request id can populate `ProtocolInvocation::request_id`.
//! - The invoker is the existing forward path; this module never opens a live
//!   ext-host connection itself.

use std::sync::Arc;

use Common::Error::Common as Error_Common;
use serde_json::Value;

use super::Proactor::{
	Invocation::{InvokerFuture, ProtocolInvocation, ProtocolInvoker},
	Outcome::{Outcome, ProviderError},
	Runtime::Runtime,
};
use crate::Environment::{
	Language::ReactorProviders::Providers::Catalog::Catalog,
	LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::ForwardCancellable,
	MountainEnvironment::MountainEnvironment,
};

/// Whether `wire` is a `<protocol>$<method>` pair listed by the derived
/// protocol catalog.
pub fn Is_Protocol_Wire(wire:&str) -> bool {
	let Some((protocol, method)) = wire.split_once('$') else {
		return false;
	};

	if protocol.is_empty() || method.is_empty() {
		return false;
	}

	let method = format!("${method}");

	Catalog::Current()
		.protocol(protocol)
		.is_some_and(|descriptor| descriptor.has_method(&method))
}

/// Text of a non-delivered outcome for string-error callers.
fn Error_Text(outcome:&Outcome) -> String {
	match outcome {
		Outcome::Delivered(_) => String::new(),

		Outcome::Failed(error) | Outcome::Degraded(error) => error.to_string(),

		Outcome::Gap(gap) => gap.to_string(),

		Outcome::TimedOut => "provider operation timed out".to_string(),

		Outcome::Cancelled => "provider operation cancelled".to_string(),
	}
}

/// Build one protocol invocation with the canonical sidecar and `$`-prefixed
/// method.
fn Invocation(
	protocol:&str,

	method:&str,

	arguments:Value,
) -> ProtocolInvocation {
	let method = if method.starts_with('$') {
		method.to_string()
	} else {
		format!("${method}")
	};

	ProtocolInvocation {
		protocol:protocol.to_string(),

		method,

		sidecar:"cocoon-main".to_string(),

		arguments,

		request_id:None,
	}
}

/// Route one `ExtHostAuthentication$*` request through the shared proactor
/// using the existing cancellable forward as the invoker.
///
/// Returns the raw sidecar reply on `Delivered`; every other outcome is
/// returned as the existing string-error text so callers keep their
/// `Authentication.<Method> failed: <text>` `IPCError` mapping.
pub async fn Authentication_Request(
	Environment:&MountainEnvironment,

	Method:&str,

	Arguments:Value,
) -> Result<Value, String> {
	let Invocation = Invocation("ExtHostAuthentication", Method, Arguments);

	let OwnedEnvironment = Environment.clone();

	let Invoker:ProtocolInvoker =
		Arc::new(move |Invocation:ProtocolInvocation| -> InvokerFuture {
			let Environment = OwnedEnvironment.clone();

			let SideCar = Invocation.sidecar.clone();

			let Method = Invocation.method.trim_start_matches('$').to_string();

			let Wire = format!("{}${}", Invocation.protocol, Method);

			let Arguments = Invocation.arguments.clone();

			let RequestID = Invocation.request_id.clone();

			let Cancellations = Environment
				.ApplicationState
				.Feature
				.LanguageProviderCancellations
				.clone();

			Box::pin(async move {
				ForwardCancellable(
					SideCar,
					Wire,
					Arguments,
					Cancellations,
					RequestID,
				)
				.await
				.map_err(ProviderError::FromCommon)
			})
		});

	match Runtime::Shared().Invoke_Protocol(Invocation, Invoker).await {
		Outcome::Delivered(value) => Ok(value),

		Outcome::Failed(ProviderError::Forward { description }) => {
			Err(description)
		},

		other => Err(Error_Text(&other)),
	}
}

/// Route one protocol wire through the shared proactor using the existing
/// direct `SendRequest` path as the invoker; failures keep the caller's
/// `IPCError` description shape.
pub async fn Reverse_Request(
	_Environment:&MountainEnvironment,

	Wire:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, Error_Common::Enum> {
	let Some((protocol, method)) = Wire.split_once('$') else {
		return Direct_Reverse(Wire, Parameters, Timeout).await;
	};

	let Invocation = Invocation(protocol, method, Parameters);

	let WireOwned = Wire.to_string();

	let Invoker:ProtocolInvoker =
		Arc::new(move |Invocation:ProtocolInvocation| -> InvokerFuture {
			let Wire = WireOwned.clone();

			let Arguments = Invocation.arguments.clone();

			Box::pin(async move {
				crate::Vine::Client::Dispatch::SendRequest::Fn(
					"cocoon-main",
					Wire.clone(),
					Arguments,
					Timeout,
				)
				.await
				.map_err(|Error| {
					ProviderError::Forward {
						description:format!("{} failed: {:?}", Wire, Error),
					}
				})
			})
		});

	match Runtime::Shared().Invoke_Protocol(Invocation, Invoker).await {
		Outcome::Delivered(value) => Ok(value),

		Outcome::Failed(ProviderError::Forward { description }) => {
			Err(Error_Common::Enum::IPCError { Description:description })
		},

		other => other.Into_Result(),
	}
}

/// Direct `SendRequest` path used when a wire is not a listed protocol pair.
async fn Direct_Reverse(
	Wire:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, Error_Common::Enum> {
	crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		Wire.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!("{} failed: {:?}", Wire, Error),
		}
	})
}

/// Route one `ExtHostComments$*` request through the shared proactor; a
/// forward failure keeps the direct path's error text string.
pub async fn Comments_Request(
	_Environment:&MountainEnvironment,

	Wire:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, String> {
	let Some((protocol, method)) = Wire.split_once('$') else {
		return crate::Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",
			Wire.to_string(),
			Parameters,
			Timeout,
		)
		.await
		.map_err(|Error| format!("{:?}", Error));
	};

	let Invocation = Invocation(protocol, method, Parameters);

	let WireOwned = Wire.to_string();

	let Invoker:ProtocolInvoker =
		Arc::new(move |Invocation:ProtocolInvocation| -> InvokerFuture {
			let Wire = WireOwned.clone();

			let Arguments = Invocation.arguments.clone();

			Box::pin(async move {
				crate::Vine::Client::Dispatch::SendRequest::Fn(
					"cocoon-main",
					Wire.clone(),
					Arguments,
					Timeout,
				)
				.await
				.map_err(|Error| {
					ProviderError::Forward {
						description:format!("{:?}", Error),
					}
				})
			})
		});

	match Runtime::Shared().Invoke_Protocol(Invocation, Invoker).await {
		Outcome::Delivered(value) => Ok(value),

		Outcome::Failed(ProviderError::Forward { description }) => {
			Err(description)
		},

		other => Err(Error_Text(&other)),
	}
}
