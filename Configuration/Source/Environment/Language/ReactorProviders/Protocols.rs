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
//! - `Sidecar_Request(sidecar, wire, parameters, timeout)` routes the reverse
//!   requests of `TerminalProvider` and `DebugProvider` through the same
//!   proactor on the caller's sidecar. A protocol-prefixed wire keeps its
//!   prefix; a bare terminal request wire (`$startExtensionTerminal`,
//!   `$provideLinks`, `$provideTerminalCompletions`,
//!   `$provideTerminalQuickFixes`, `$createContributedProfileTerminal`) is
//!   admitted through the unique derived protocol that carries the method as a
//!   manifest request (`ExtHostTerminalService`) while the invoker forwards the
//!   original bare wire verbatim. A transport failure keeps the direct
//!   `SendRequestToSideCar` error shape `IPCError { Description: <error> }`;
//!   wires no catalog request lists keep the direct `SendRequest` path.
//! - `Language_Model_Request(run_time, wire, parameters, timeout)` wraps
//!   `Reverse_Request` for the `MainThreadLanguageModels` reverse senders
//!   (`ExtHostChatProvider$startChatRequest`, `$provideTokenLength`,
//!   `$isFileIgnored`, `ExtHostLanguageModelTools$invokeTool`,
//!   `$countTokensForInvocation`, `ExtHostEmbeddings$provideEmbeddings`,
//!   `ExtHostAiEmbeddingVector$provideAiEmbeddingVector`,
//!   `ExtHostAiRelatedInformation$provideAiRelatedInformation` and
//!   `ExtHostChatProvider$provideLanguageModelChatInfo`). It keeps the direct
//!   `Utilities::ReverseRequest` call shape and maps a forward failure back to
//!   the same string-error text `"<wire>: <debug error>"`; non-forward proactor
//!   outcomes keep their bounded outcome text.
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
//!   `ExtHostChatProvider$acceptResponsePart`,
//!   `ExtHostChatProvider$acceptResponseDone`, the bare `$acceptLanguageIds`
//!   language-registry push and the bare `$release*` /
//!   `$handleInlineCompletion*` / `$freeInlineCompletionsList` lifecycle
//!   notifications are manifest notifications: under `ReactorProviders` +
//!   `ReactorBestEffort` they are submitted verbatim through
//!   `Notify_Best_Effort` and a non-accepted outcome is logged through
//!   `Notify_Detail`; otherwise they stay on the direct `SendNotification`
//!   route and a transport failure is logged, never silently discarded.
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
//!   never enter the request proactor; they keep their notification paths. The
//!   bare notification wires (`$acceptLanguageIds` and the
//!   `ExtHostLanguageFeatures` lifecycle callbacks) carry no `<protocol>$`
//!   prefix, so they are not `Is_Protocol_Wire` catalog entries;
//!   `Notify_Best_Effort` forwards them verbatim and never promotes them to
//!   requests. `ExtHostLanguageFeatures` is catalogued as the `ProviderType`
//!   kind descriptors rather than as a protocol descriptor, so its lifecycle
//!   notifications are intentionally not reported by
//!   `Is_Protocol_Notification`. `ExtHostComments$updateCommentThread` and
//!   `ExtHostComments$updateCommentThreadTemplate` are manifest requests and
//!   are routed through `Comments_Request`.
//! - No protocol descriptor was added for the language-model wires: every one
//!   is already derived from its manifest `Reverse/*/Request` entry on
//!   `ExtHostChatProvider`, `ExtHostLanguageModelTools`, `ExtHostEmbeddings`,
//!   `ExtHostAiEmbeddingVector` or `ExtHostAiRelatedInformation`, and each
//!   descriptor is retained through its `$provide*`/`$invoke*` callback. The
//!   only intentionally direct request paths left in `MainThreadLanguageModels`
//!   are compiled when `ReactorProviders` is off (`Utilities::ReverseRequest`,
//!   `ReverseRequestCancellable`) or when `ReactorBestEffort` is off (the
//!   `Direct` notification arms).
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
use crate::{
	Environment::{
		Language::ReactorProviders::Providers::Catalog::Catalog,
		LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::ForwardCancellable,
		MountainEnvironment::MountainEnvironment,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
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
		.protocol(Resolve_Protocol(protocol))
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
		.protocol(Resolve_Protocol(protocol))
		.and_then(|descriptor| descriptor.method(&method))
		.is_some_and(|descriptor| !descriptor.request)
}

/// Maps a manifest handler-wire prefix that differs from the proxy target key
/// onto the catalogued protocol. `ExtHostDebug$*` reverse rows are proxied by
/// `ExtHostDebugService`; senders use both prefixes.
fn Resolve_Protocol(Protocol:&str) -> &str {
	if Catalog::Current().protocol(Protocol).is_some() {
		Protocol
	} else if Protocol == "ExtHostDebug" {
		"ExtHostDebugService"
	} else {
		Protocol
	}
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
	Protocol_Invocation_On("cocoon-main", protocol, method, arguments)
}

/// Build one protocol invocation on `Sidecar` with the canonical `$`-prefixed
/// method.
fn Protocol_Invocation_On(
	sidecar:&str,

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

		sidecar:sidecar.to_string(),

		arguments,

		request_id:None,
	}
}

/// Resolve `Wire` to the `(protocol, method)` pair the derived catalog admits
/// as a manifest request.
///
/// A protocol-prefixed wire keeps its own prefix. A bare `$method` wire (the
/// terminal reverse requests Mountain sends without a prefix) is resolved
/// through the unique derived protocol whose descriptor carries that exact
/// method as a manifest request. `None` means the wire is not a catalogued
/// request (notification, unknown or ambiguous), so the caller keeps the
/// direct path.
fn Protocol_Target(Wire:&str) -> Option<(String, String)> {
	if let Some((Protocol, Method)) = Wire.split_once('$') {
		if !Protocol.is_empty() && !Method.is_empty() {
			let Method = format!("${Method}");

			let Protocol = Resolve_Protocol(Protocol);

			let Descriptor = Catalog::Current().protocol(Protocol)?;

			let Entry = Descriptor.method(&Method)?;

			if !Entry.request {
				return None;
			}

			return Some((Protocol.to_string(), Method));
		}
	}

	if !Wire.starts_with('$') || Wire.len() <= 1 {
		return None;
	}

	let mut Found:Option<(String, String)> = None;

	for Descriptor in Catalog::Current().protocols() {
		let Some(Entry) = Descriptor.method(Wire) else {
			continue;
		};

		if !Entry.request {
			continue;
		}

		if Found.is_some() {
			return None;
		}

		Found = Some((Descriptor.key.clone(), Wire.to_string()));
	}

	Found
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
		super::Providers::Protocols::Provider_Reverse_Request_Wires,
		Catalog,
		Invocation,
		Is_Protocol_Notification,
		Is_Protocol_Wire,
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
	/// Every request wire sent by `MainThreadLanguageModels` (including the
	/// provider model-info collection and the chat/tool/embedding/related-info
	/// callbacks) is listed here too, so `Language_Model_Request` only ever
	/// routes manifest requests.
	#[test]
	fn language_model_reverse_wires_are_catalogued_protocol_requests() {
		let catalog = Catalog::Current();

		for wire in [
			"ExtHostChatProvider$provideLanguageModelChatInfo",
			"ExtHostChatProvider$isFileIgnored",
			"ExtHostChatProvider$startChatRequest",
			"ExtHostChatProvider$provideTokenLength",
			"ExtHostLanguageModelTools$invokeTool",
			"ExtHostLanguageModelTools$countTokensForInvocation",
			"ExtHostEmbeddings$provideEmbeddings",
			"ExtHostAiEmbeddingVector$provideAiEmbeddingVector",
			"ExtHostAiRelatedInformation$provideAiRelatedInformation",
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
			"ExtHostChatProvider$acceptResponsePart",
			"ExtHostChatProvider$acceptResponseDone",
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

	/// `Language_Model_Request` keeps the direct `Utilities::ReverseRequest`
	/// string error for a forward failure (`"<wire>: <debug error>"`) and does
	/// not rewrite bounded non-forward proactor outcome text.
	#[test]
	fn language_model_error_text_matches_direct_reverse_request_shape() {
		let wire = "ExtHostChatProvider$startChatRequest";

		assert_eq!(
			super::Language_Model_Error_Text(
				wire,
				format!("{wire} failed: RequestCanceled"),
			),
			format!("{wire}: RequestCanceled")
		);

		assert_eq!(
			super::Language_Model_Error_Text(
				"ExtHostLanguageModelTools$invokeTool",
				"ExtHostLanguageModelTools$invokeTool failed: Timeout"
					.to_string(),
			),
			"ExtHostLanguageModelTools$invokeTool: Timeout"
		);

		assert_eq!(
			super::Language_Model_Error_Text(
				wire,
				"provider operation timed out".to_string(),
			),
			"provider operation timed out"
		);

		assert_eq!(
			super::Language_Model_Error_Text(
				wire,
				"provider proactor overloaded (max_in_flight=8)".to_string(),
			),
			"provider proactor overloaded (max_in_flight=8)"
		);
	}

	/// Bare notification wires (the language-registry push and the
	/// `ExtHostLanguageFeatures` lifecycle callbacks) have no `<protocol>$`
	/// prefix, so they are intentionally not catalog protocol wires and never
	/// enter the request proactor; `Notify_Best_Effort` forwards them verbatim.
	#[test]
	fn bare_notification_wires_stay_outside_the_protocol_catalog() {
		for wire in [
			"$acceptLanguageIds",
			"$releaseCompletionItems",
			"$handleInlineCompletionDidShow",
			"$freeInlineCompletionsList",
			"$handleInlineCompletionSetProviderOption",
		] {
			assert!(
				!Is_Protocol_Wire(wire),
				"{wire} must not be admitted as a protocol request"
			);

			assert!(
				!Is_Protocol_Notification(wire),
				"{wire} is a bare manifest notification, not a catalog method"
			);
		}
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

	/// Every reverse request sent by `TerminalProvider` (bare terminal wires)
	/// and `DebugProvider` (protocol-prefixed debug wires) resolves to a
	/// derived protocol method that the manifest declares as a request.
	#[test]
	fn sidecar_request_wires_resolve_to_catalogued_protocol_requests() {
		for (wire, protocol, method) in [
			(
				"$startExtensionTerminal",
				"ExtHostTerminalService",
				"$startExtensionTerminal",
			),
			("$provideLinks", "ExtHostTerminalService", "$provideLinks"),
			(
				"$provideTerminalCompletions",
				"ExtHostTerminalService",
				"$provideTerminalCompletions",
			),
			(
				"$provideTerminalQuickFixes",
				"ExtHostTerminalService",
				"$provideTerminalQuickFixes",
			),
			(
				"$createContributedProfileTerminal",
				"ExtHostTerminalService",
				"$createContributedProfileTerminal",
			),
			(
				"ExtHostDebugService$resolveDebugConfiguration",
				"ExtHostDebugService",
				"$resolveDebugConfiguration",
			),
			(
				"ExtHostDebugService$substituteVariables",
				"ExtHostDebugService",
				"$substituteVariables",
			),
			(
				"ExtHostDebugService$resolveDebugConfigurationWithSubstitutedVariables",
				"ExtHostDebugService",
				"$resolveDebugConfigurationWithSubstitutedVariables",
			),
			(
				"ExtHostDebugService$provideDebugAdapter",
				"ExtHostDebugService",
				"$provideDebugAdapter",
			),
			(
				"ExtHostDebugService$startDASession",
				"ExtHostDebugService",
				"$startDASession",
			),
			(
				"ExtHostDebugService$stopDASession",
				"ExtHostDebugService",
				"$stopDASession",
			),
			(
				"ExtHostDebugService$provideDebugConfigurations",
				"ExtHostDebugService",
				"$provideDebugConfigurations",
			),
			(
				"ExtHostDebug$sendDAPRequest",
				"ExtHostDebugService",
				"$sendDAPRequest",
			),
		] {
			assert_eq!(
				super::Protocol_Target(wire),
				Some((protocol.to_string(), method.to_string())),
				"{wire} must resolve to {protocol}::{method}"
			);

			let descriptor = Catalog::Current()
				.protocol(protocol)
				.unwrap_or_else(|| panic!("missing protocol {protocol}"));

			let entry = descriptor
				.method(method)
				.unwrap_or_else(|| panic!("missing method {method}"));

			assert!(entry.request, "{wire} must be a manifest request");
		}
	}

	/// Notifications and unknown wires never resolve to a request target, so
	/// `Sidecar_Request` keeps the direct path for them; a notification is
	/// never promoted to a proactor request.
	#[test]
	fn sidecar_request_rejects_notifications_and_unknown_wires() {
		for wire in [
			"$acceptTerminalClosed",
			"$acceptTerminalProcessData",
			"$acceptTerminalProcessExit",
			"$acceptDefaultProfile",
			"$activateLink",
			"$onDidChangeBreakpoints",
			"ExtHostDebugService$acceptDebugSessionActiveChanged",
			"ExtHostDebugService$acceptDebugSessionCustomEvent",
			"ExtHostDebugService$acceptDebugSessionTerminated",
			"ExtHostComments$deleteCommentThread",
			"ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens",
			"ExtHostAuthentication$onDidChangeAuthenticationSessions",
			"not-a-wire",
			"",
		] {
			assert_eq!(
				super::Protocol_Target(wire),
				None,
				"{wire} must not enter the request proactor"
			);
		}
	}

	/// The sidecar-aware invocation keeps the caller's sidecar and arguments
	/// and adds the canonical `$` prefix only when missing.
	#[test]
	fn protocol_invocation_on_keeps_sidecar_and_arguments() {
		let invocation = super::Protocol_Invocation_On(
			"worker-2",
			"ExtHostTerminalService",
			"provideLinks",
			json!([7, "line"]),
		);

		assert_eq!(invocation.protocol, "ExtHostTerminalService");

		assert_eq!(invocation.method, "$provideLinks");

		assert_eq!(invocation.sidecar, "worker-2");

		assert_eq!(invocation.arguments, json!([7, "line"]));

		assert_eq!(invocation.request_id, None);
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

/// Map a `Reverse_Request` failure description back to the string error the
/// direct `Utilities::ReverseRequest` produced for the same transport failure.
///
/// `Reverse_Request` describes a forward failure as
/// `"<wire> failed: <debug error>"`; the direct helper returned
/// `"<wire>: <debug error>"`. Every other outcome (proactor backstop timeout,
/// cancellation, overload or gap) is not a transport failure and keeps its
/// bounded description unchanged.
fn Language_Model_Error_Text(Wire:&str, Description:String) -> String {
	if let Some(Rest) = Description
		.strip_prefix(Wire)
		.and_then(|Rest| Rest.strip_prefix(" failed: "))
	{
		format!("{}: {}", Wire, Rest)
	} else {
		Description
	}
}

/// Route one reverse request on `Sidecar` through the shared protocol
/// proactor using the existing direct `SendRequest` path as the invoker.
///
/// `Wire` is forwarded verbatim: a bare terminal wire such as
/// `$startExtensionTerminal` or `$provideLinks` stays bare, and a prefixed
/// debug wire such as `ExtHostDebugService$resolveDebugConfiguration` keeps
/// its prefix. The proactor receives the derived `(protocol, method)` pair so
/// admission still validates against catalog facts. A transport failure keeps
/// the direct `SendRequestToSideCar` error shape `IPCError { Description:
/// <error> }`; proactor backstop, overload and cancellation outcomes keep
/// their bounded `Into_Result` text. A wire no catalog request lists keeps the
/// direct `SendRequest` path.
pub async fn Sidecar_Request(
	Sidecar:&str,

	Wire:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, Error_Common::Enum> {
	let Some((Protocol, Method)) = Protocol_Target(Wire) else {
		return Direct_Sidecar_Request(Sidecar, Wire, Parameters, Timeout)
			.await;
	};

	let Invocation =
		Protocol_Invocation_On(Sidecar, &Protocol, &Method, Parameters);

	let SidecarOwned = Sidecar.to_string();

	let WireOwned = Wire.to_string();

	let Invoker:ProtocolInvoker =
		Arc::new(move |Invocation:ProtocolInvocation| -> InvokerFuture {
			let Sidecar = SidecarOwned.clone();

			let Wire = WireOwned.clone();

			let Arguments = Invocation.arguments.clone();

			Box::pin(async move {
				crate::Vine::Client::Dispatch::SendRequest::Fn(
					&Sidecar, Wire, Arguments, Timeout,
				)
				.await
				.map_err(|Error| {
					ProviderError::Forward { description:Error.to_string() }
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

/// Direct `SendRequest` path kept for wires no derived protocol catalog lists
/// as manifest requests. Maps the transport error exactly like
/// `IPC::Provider::Trait::SendRequestToSideCar` (`IPCError { Description:
/// <error> }`).
async fn Direct_Sidecar_Request(
	Sidecar:&str,

	Wire:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, Error_Common::Enum> {
	crate::Vine::Client::Dispatch::SendRequest::Fn(
		Sidecar,
		Wire.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| {
		Error_Common::Enum::IPCError { Description:Error.to_string() }
	})
}

/// Route one `MainThreadLanguageModels` reverse request through
/// `Reverse_Request` with the same call shape and error text as
/// `Utilities::ReverseRequest`.
///
/// Every request wire the language-model effect sends is a manifest request on
/// a derived protocol descriptor (`ExtHostChatProvider$startChatRequest`,
/// `$provideTokenLength`, `$isFileIgnored`, `$provideLanguageModelChatInfo`,
/// `ExtHostLanguageModelTools$invokeTool`,
/// `$countTokensForInvocation`, `ExtHostEmbeddings$provideEmbeddings`,
/// `ExtHostAiEmbeddingVector$provideAiEmbeddingVector`,
/// `ExtHostAiRelatedInformation$provideAiRelatedInformation`), so the shared
/// proactor admits it with the existing direct `SendRequest` invoker, the
/// caller's timeout, the backstop above it and the same cancellation path.
/// Manifest notifications (`acceptResponsePart`, `acceptResponseDone`) are
/// never sent through this request helper.
pub async fn Language_Model_Request(
	run_time:&Arc<ApplicationRunTime>,

	Wire:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, String> {
	match Reverse_Request(&run_time.Environment, Wire, Parameters, Timeout)
		.await
	{
		Ok(Value_) => Ok(Value_),

		Err(Error_Common::Enum::IPCError { Description }) => {
			Err(Language_Model_Error_Text(Wire, Description))
		},

		Err(Other) => Err(Other.to_string()),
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
				Vine::Client::Dispatch::SendRequest::Cancellable::Fn(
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
						Vine::Client::Dispatch::SendRequest::Cancellable::Fn(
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
