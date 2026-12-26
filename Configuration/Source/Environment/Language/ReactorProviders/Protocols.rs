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
//!   invoker. The proactor deadline is a backstop one second above the caller's
//!   transport timeout, so the transport settles first with its native error
//!   shape. A `Failed(Forward { description })` outcome maps back to the same
//!   `IPCError { Description: description }` the direct path produced.
//! - `Comments_Request(environment, wire, parameters, timeout)` does the same
//!   for every `ExtHostComments$*` request issued by the `CommentsProvider`
//!   senders: `$provideCommentingRanges`, `$createCommentThreadTemplate`,
//!   `$updateCommentThreadTemplate`, `$updateCommentThread`,
//!   `$setActiveComment` and `$toggleReaction`. A forward failure maps back to
//!   the same error text string the direct path produced.
//! - `Settings_Search_Request(environment, wire, parameters, timeout, signal)`
//!   routes the `ExtHostAiSettingsSearch$startSearch` fan-out request through
//!   the shared proactor. With a cancellation signal the invoker is the
//!   existing `SendRequest::Cancellable` path (same watch signal, so cancel
//!   still sends `CancelOperation` for the Vine request id); without one it is
//!   the existing `SendRequest` path. Both keep the 15 s transport timeout and
//!   the `"<wire>: <error>"` error text; the proactor deadline is a backstop
//!   above the transport timeout.
//! - Notifications are never admitted as protocol invocations. The manifest
//!   marks `ExtHostComments$deleteCommentThread`,
//!   `ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens` and
//!   `ExtHostAuthentication$onDidUnregisterAuthenticationProvider` as
//!   `Notification`; `Invoke_Protocol` is a request/response path and is not
//!   used for them. `Is_Protocol_Notification(wire)` reports a catalogued
//!   protocol method the manifest declares as a notification.
//!   `Notify_Best_Effort(wire, parameters)` (compiled with `ReactorBestEffort`)
//!   hands a fire-and-forget notification to the bounded
//!   `ReactorBestEffort::Submit` proactor verbatim, preserving its notification
//!   semantics while counting/retrying degraded delivery; callers log
//!   non-accepted outcomes via `Notify_Detail`. Notifications with an explicit
//!   caller-visible `Result` (`SendDeleteCommentThread`,
//!   `OnDidChangeDynamicAuthProviderTokens`) stay on the direct
//!   `SendNotification` route and map the transport error explicitly.
//! - Every helper is only called from a `#[cfg(feature = "ReactorProviders")]`
//!   branch; the feature-off branch of each caller keeps the original direct
//!   `ProxyCocoon` / `SendRequest` implementation unchanged.
//!
//! ## Limits
//!
//! - Only request/response protocol wires are admitted by `Invoke_Protocol`.
//!   Fire-and-forget notifications (`ExtHostComments$deleteCommentThread`,
//!   `ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens`,
//!   `ExtHostAuthentication$onDidUnregisterAuthenticationProvider`,
//!   `ExtHostChatProvider$acceptResponse*` and the model/tool change pushes)
//!   never enter the request proactor; they keep their notification paths.
//!   `ExtHostComments$updateCommentThread` and
//!   `ExtHostComments$updateCommentThreadTemplate` are manifest requests and
//!   are routed through `Comments_Request`.
//! - `ExtHostAiSettingsSearch` is derived like every other protocol from the
//!   Rest `Proxies` row, the manifest `Reverse/` request route
//!   `ExtHostAiSettingsSearch$startSearch` and the Water
//!   `ExtHostAiSettingsSearchShape/$startSearch` method. Because `$startSearch`
//!   is not a provider-style callback and no registration API references the
//!   protocol, `Catalog::Build` retains it through the explicit
//!   `Provider_Reverse_Request_Wires` allow-list. The sender is the
//!   `MainThreadLanguageModels` settings-search effect, which calls
//!   `Settings_Search_Request` under `ReactorProviders`.
//! - `AuthenticationProvider` builds its invocations without a renderer request
//!   id, so cancellation is cooperative on drop/timeout; a caller that has a
//!   request id can populate `ProtocolInvocation::request_id`.
//! - The invoker is the existing forward path; this module never opens a live
//!   ext-host connection itself.

use std::{sync::Arc, time::Duration};

use Common::Error::Common as Error_Common;

use serde_json::Value;

use tokio::sync::watch;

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

/// Whether `wire` is a `<protocol>$<method>` pair the derived catalog lists as
/// a non-request method (a manifest `Notification` route, or a Water-only
/// method that has no manifest request route and therefore `request == false`).
pub fn Is_Protocol_Notification(wire:&str) -> bool {

	let Some((protocol, method)) = wire.split_once('$') else {
		return false;
	};

	if protocol.is_empty() || method.is_empty() {
		return false;
	}

	let method = format!("${method}");

	Catalog::Current()
		.protocol(protocol)
		.and_then(|descriptor| descriptor.method(&method))
		.is_some_and(|descriptor| !descriptor.request)
}

/// Proactor deadline for a transport call whose own timeout is `Timeout`
/// milliseconds.
///
/// Kept one second above the transport deadline so `SendRequest` /
/// `ForwardCancellable` settles first with its native error shape and sends
/// `CancelOperation` on its own timeout path. `0` means the Vine default
/// client limit, so the proactor's configured backstop is used.
fn Transport_Backstop(Timeout:u64) -> Duration {

	if Timeout == 0 {
		Runtime::Shared().Config().timeout
	} else {
		Duration::from_millis(Timeout.saturating_add(1000))
	}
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

	match Runtime::Shared()
		.Invoke_Protocol_Within(Invocation, Invoker, Transport_Backstop(5000))
		.await
	{
		Outcome::Delivered(value) => Ok(value),

		Outcome::Failed(ProviderError::Forward { description }) => {
			Err(description)
		},

		other => Err(Error_Text(&other)),
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::{
		Catalog,
		Invocation,
		Is_Protocol_Notification,
		Is_Protocol_Wire,
		Provider_Reverse_Request_Wires,
	};

	/// Every `ExtHostComments$*` request sender in `CommentsProvider::Emit`
	/// maps to a manifest-declared request on the derived protocol descriptor;
	/// `$deleteCommentThread` is a notification and is not a request wire.
	#[test]
	fn comments_request_wires_are_catalogued_protocol_requests() {
		let catalog = Catalog::Current();

		let comments = catalog
			.protocol("ExtHostComments")
			.expect("ExtHostComments descriptor");

		for wire in [
			"ExtHostComments$provideCommentingRanges",

			"ExtHostComments$createCommentThreadTemplate",

			"ExtHostComments$updateCommentThreadTemplate",

			"ExtHostComments$updateCommentThread",

			"ExtHostComments$setActiveComment",

			"ExtHostComments$toggleReaction",
		] {
			let (_, method) = wire.split_once('$').expect("protocol wire");

			let name = format!("${method}");

			let descriptor = comments
				.method(&name)
				.unwrap_or_else(|| panic!("missing {name}"));

			assert_eq!(descriptor.wire, wire, "{wire}");

			assert!(descriptor.request, "{wire} must be a manifest request");

			assert!(Is_Protocol_Wire(wire), "{wire} must be routed");
		}

		let delete = comments
			.method("$deleteCommentThread")
			.expect("deleteCommentThread notification");

		assert_eq!(delete.wire, "ExtHostComments$deleteCommentThread");

		assert!(
			!delete.request,

			"deleteCommentThread is a manifest notification"
		);
	}

	/// Every `ExtHostAuthentication$*` request issued by `ProxyAuthentication`
	/// is catalogued as a manifest request; the two auth notifications are
	/// catalogued as notifications and are not request wires.
	#[test]
	fn authentication_request_wires_are_catalogued_protocol_requests() {
		let catalog = Catalog::Current();

		let authentication = catalog
			.protocol("ExtHostAuthentication")
			.expect("ExtHostAuthentication descriptor");

		for wire in [
			"ExtHostAuthentication$getSession",

			"ExtHostAuthentication$getAccounts",

			"ExtHostAuthentication$getSessions",

			"ExtHostAuthentication$createSession",

			"ExtHostAuthentication$removeSession",

			"ExtHostAuthentication$getSessionsFromChallenges",

			"ExtHostAuthentication$createSessionFromChallenges",

			"ExtHostAuthentication$registerDynamicAuthProvider",

			"ExtHostAuthentication$registerXaaAuthProvider",
		] {
			let (_, method) = wire.split_once('$').expect("protocol wire");

			let name = format!("${method}");

			let descriptor = authentication
				.method(&name)
				.unwrap_or_else(|| panic!("missing {name}"));

			assert_eq!(descriptor.wire, wire, "{wire}");

			assert!(descriptor.request, "{wire} must be a manifest request");

			assert!(Is_Protocol_Wire(wire), "{wire} must be routed");
		}

		for wire in [
			"ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens",

			"ExtHostAuthentication$onDidUnregisterAuthenticationProvider",
		] {
			let (_, method) = wire.split_once('$').expect("protocol wire");

			let descriptor = authentication
				.method(&format!("${method}"))
				.unwrap_or_else(|| panic!("missing notification {wire}"));

			assert!(!descriptor.request, "{wire} must stay a notification");
		}
	}

	/// Every reverse wire sent by `LanguageModelProvider` is catalogued as a
	/// manifest request, so `ReverseRequest` admits it through the proactor.
	#[test]
	fn language_model_reverse_wires_are_catalogued_protocol_requests() {
		let catalog = Catalog::Current();

		for wire in [
			"ExtHostChatProvider$provideLanguageModelChatInfo",

			"ExtHostChatProvider$isFileIgnored",

			"ExtHostLanguageModelTools$invokeTool",

			"ExtHostEmbeddings$provideEmbeddings",

			"ExtHostAiEmbeddingVector$provideAiEmbeddingVector",
		] {
			let (protocol, method) =
				wire.split_once('$').expect("protocol wire");

			let descriptor = catalog
				.protocol(protocol)
				.unwrap_or_else(|| panic!("missing protocol {protocol}"));

			let method = descriptor
				.method(&format!("${method}"))
				.unwrap_or_else(|| panic!("missing method {wire}"));

			assert_eq!(method.wire, wire, "{wire}");

			assert!(method.request, "{wire} must be a manifest request");

			assert!(Is_Protocol_Wire(wire), "{wire} must be routed");
		}
	}

	/// Every provider-family reverse-request wire is a manifest request on a
	/// catalogued protocol. `ExtHostAiSettingsSearch$startSearch` is admitted
	/// solely through this allow-list and stays a request, not a notification.
	#[test]
	fn provider_reverse_request_wires_are_catalogued_manifest_requests() {
		let catalog = Catalog::Current();

		for wire in Provider_Reverse_Request_Wires {
			let (protocol, method) =
				wire.split_once('$').expect("protocol wire");

			let descriptor = catalog
				.protocol(protocol)
				.unwrap_or_else(|| panic!("missing protocol {protocol}"));

			let method = descriptor
				.method(&format!("${method}"))
				.unwrap_or_else(|| panic!("missing method {wire}"));

			assert_eq!(method.wire, *wire, "{wire}");

			assert!(method.request, "{wire} must be a manifest request");

			assert!(Is_Protocol_Wire(wire), "{wire} must be routed");

			assert!(
				!Is_Protocol_Notification(wire),

				"{wire} must not classify as a notification"
			);
		}

		let settings = catalog
			.protocol("ExtHostAiSettingsSearch")
			.expect("ExtHostAiSettingsSearch descriptor");

		assert_eq!(settings.shape, "ExtHostAiSettingsSearchShape");

		assert!(!settings.has_provider_callback());

		let start = settings.method("$startSearch").expect("$startSearch");

		assert_eq!(start.wire, "ExtHostAiSettingsSearch$startSearch");

		assert!(start.request);

		assert!(Is_Protocol_Wire("ExtHostAiSettingsSearch$startSearch"));
	}

	/// Provider manifest notifications are catalogued as methods but never as
	/// requests, so they stay off the request proactor.
	#[test]
	fn provider_notification_wires_are_catalogued_notifications() {
		let catalog = Catalog::Current();

		for wire in [
			"ExtHostComments$deleteCommentThread",

			"ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens",

			"ExtHostAuthentication$onDidUnregisterAuthenticationProvider",

			"ExtHostChatProvider$onChatModelsChange",

			"ExtHostChatProvider$updateModelAccesslist",

			"ExtHostChatProvider$cancelLanguageModelChatRequest",

			"ExtHostEmbeddings$acceptEmbeddingModels",

			"ExtHostLanguageModelTools$onDidChangeTools",
		] {
			let (protocol, method) =
				wire.split_once('$').expect("protocol wire");

			let descriptor = catalog
				.protocol(protocol)
				.unwrap_or_else(|| panic!("missing protocol {protocol}"));

			let method = descriptor
				.method(&format!("${method}"))
				.unwrap_or_else(|| panic!("missing notification {wire}"));

			assert_eq!(method.wire, wire);

			assert!(!method.request, "{wire} must stay a notification");

			assert!(
				Is_Protocol_Notification(wire),

				"{wire} must classify as a notification"
			);

			assert!(Is_Protocol_Wire(wire), "{wire} is catalogued");
		}

		assert!(!Is_Protocol_Notification(
			"ExtHostAiSettingsSearch$startSearch"
		));

		assert!(!Is_Protocol_Notification(
			"ExtHostNotAProtocol$onChatModelsChange"
		));

		assert!(!Is_Protocol_Notification("no-dollar-sign"));
	}

	/// Accepted best-effort notification outcomes stay silent; degraded,
	/// dropped, skipped and failed outcomes carry bounded detail and kind.
	#[cfg(feature = "ReactorBestEffort")]
	#[test]
	fn notify_detail_reports_only_non_accepted_outcomes() {
		use Reactor::BestEffort::Outcome as BestEffortOutcome;

		assert!(super::Notify_Detail(&BestEffortOutcome::queued(())).is_none());

		assert!(
			super::Notify_Detail(&BestEffortOutcome::delivered(())).is_none()
		);

		let failed = super::Notify_Detail(&BestEffortOutcome::<()>::failed(
			"transport down",

			2,
		))
		.expect("failed detail");

		assert!(failed.contains("transport down"));

		assert!(failed.contains("kind=failed"));

		let dropped = super::Notify_Detail(&BestEffortOutcome::<()>::dropped(
			"lane full",
		))
		.expect("dropped detail");

		assert!(dropped.contains("lane full"));

		assert!(dropped.contains("kind=dropped"));
	}

	/// The proactor backstop sits above the transport deadline so the existing
	/// `SendRequest` / `ForwardCancellable` timeout and cancellation path
	/// settles first; a zero timeout keeps the configured proactor backstop.
	#[test]
	fn transport_backstop_is_above_the_transport_deadline() {
		assert_eq!(
			super::Transport_Backstop(15000),

			std::time::Duration::from_millis(16000)
		);

		assert_eq!(
			super::Transport_Backstop(5000),

			std::time::Duration::from_millis(6000)
		);

		assert_eq!(
			super::Transport_Backstop(0),

			super::Runtime::Shared().Config().timeout
		);
	}

	/// `Invocation` adds the canonical `$` prefix only when it is missing and
	/// keeps the sidecar, arguments and absent request id unchanged.
	#[test]
	fn invocation_normalizes_dollar_prefix_and_keeps_arguments() {
		let bare =
			Invocation("ExtHostComments", "toggleReaction", json!([1, 2, 3]));

		assert_eq!(bare.protocol, "ExtHostComments");

		assert_eq!(bare.method, "$toggleReaction");

		assert_eq!(bare.sidecar, "cocoon-main");

		assert_eq!(bare.arguments, json!([1, 2, 3]));

		assert_eq!(bare.request_id, None);

		let prefixed =
			Invocation("ExtHostComments", "$toggleReaction", json!([1, 2, 3]));

		assert_eq!(prefixed, bare);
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

	match Runtime::Shared()
		.Invoke_Protocol_Within(
			Invocation,

			Invoker,

			Transport_Backstop(Timeout),
		)
		.await
	{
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

	match Runtime::Shared()
		.Invoke_Protocol_Within(
			Invocation,

			Invoker,

			Transport_Backstop(Timeout),
		)
		.await
	{
		Outcome::Delivered(value) => Ok(value),

		Outcome::Failed(ProviderError::Forward { description }) => {
			Err(description)
		},

		other => Err(Error_Text(&other)),
	}
}

/// Route the `ExtHostAiSettingsSearch$startSearch` request through the shared
/// proactor.
///
/// `CancelSignal` selects the existing cancellable `SendRequest` path (the
/// watch receiver is moved into the invoker, so a cancel still sends
/// `CancelOperation` for the request id Vine allocates); `None` uses the
/// existing non-cancellable `SendRequest` path. Both keep the caller's
/// timeout and map a forward failure to the direct path's
/// `"<wire>: <error>"` text. Other outcomes (proactor backstop timeout,
/// cancellation, overload) are returned as `"<wire>: <text>"` errors so the
/// settings-search fan-out skips that provider as before.
pub async fn Settings_Search_Request(
	_Environment:&MountainEnvironment,

	Wire:&str,

	Parameters:Value,

	Timeout:u64,

	CancelSignal:Option<watch::Receiver<bool>>,
) -> Result<Value, String> {

	let Some((protocol, method)) = Wire.split_once('$') else {
		return match CancelSignal {
			Some(Signal) => {
				crate::Vine::Client::Dispatch::SendRequest::Cancellable::Fn(
					"cocoon-main",

					Wire.to_string(),

					Parameters,

					Timeout,

					Signal,
				)
				.await
			},

			None => {
				crate::Vine::Client::Dispatch::SendRequest::Fn(
					"cocoon-main",

					Wire.to_string(),

					Parameters,

					Timeout,
				)
				.await
			},
		}
		.map_err(|Error| format!("{}: {:?}", Wire, Error));
	};

	let Invocation = Invocation(protocol, method, Parameters);

	let WireOwned = Wire.to_string();

	let Invoker:ProtocolInvoker =
		Arc::new(move |Invocation:ProtocolInvocation| -> InvokerFuture {
			let Wire = WireOwned.clone();

			let Arguments = Invocation.arguments.clone();

			let CancelSignal = CancelSignal.clone();

			Box::pin(async move {
				let Result_ = match CancelSignal {
					Some(Signal) => {
						crate::Vine::Client::Dispatch::SendRequest::Cancellable::Fn(
							"cocoon-main",

							Wire.clone(),

							Arguments,

							Timeout,

							Signal,
						)
						.await
					},

					None => {
						crate::Vine::Client::Dispatch::SendRequest::Fn(
							"cocoon-main",

							Wire.clone(),

							Arguments,

							Timeout,
						)
						.await
					},
				};

				Result_.map_err(|Error| {
					ProviderError::Forward {
						description:format!("{}: {:?}", Wire, Error),
					}
				})
			})
		});

	match Runtime::Shared()
		.Invoke_Protocol_Within(
			Invocation,

			Invoker,

			Transport_Backstop(Timeout),
		)
		.await
	{
		Outcome::Delivered(value) => Ok(value),

		Outcome::Failed(ProviderError::Forward { description }) => {
			Err(description)
		},

		other => Err(format!("{}: {}", Wire, Error_Text(&other))),
	}
}

/// Route one fire-and-forget protocol notification through the bounded
/// best-effort notification proactor when `ReactorBestEffort` is compiled.
///
/// Never fabricates request/reply semantics: the wire and parameters are
/// submitted verbatim to `ReactorBestEffort::Submit::Fn`, which returns as
/// soon as the sidecar's bounded FIFO lane accepts the job (or with a
/// structured non-accepted outcome when overloaded or outside a runtime).
/// Delivery retries only retryable transport failures and is counted by that
/// proactor; callers log non-accepted outcomes via `Notify_Detail`.
#[cfg(feature = "ReactorBestEffort")]
pub fn Notify_Best_Effort(
	Wire:&str,

	Parameters:Value,
) -> Reactor::BestEffort::Outcome<()> {

	crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
		"cocoon-main".to_string(),

		Wire.to_string(),

		Parameters,
	)
}

/// Bounded description of a non-accepted best-effort notification outcome, or
/// `None` when the proactor accepted it (`Delivered`/`Queued`).
#[cfg(feature = "ReactorBestEffort")]
pub fn Notify_Detail(
	Submitted:&Reactor::BestEffort::Outcome<()>,
) -> Option<String> {

	use Reactor::BestEffort::Outcome as BestEffortOutcome;

	match Submitted {
		BestEffortOutcome::Delivered { .. }

		| BestEffortOutcome::Queued { .. } => None,

		Other => {
			let Detail = Other.detail().unwrap_or("notification not accepted");

			let mut End = Detail.len().min(160);

			while End > 0 && !Detail.is_char_boundary(End) {
				End -= 1;
			}

			Some(format!("{} (kind={})", &Detail[..End], Other.kind()))
		},
	}
}
