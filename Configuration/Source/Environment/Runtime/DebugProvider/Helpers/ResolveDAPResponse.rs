//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::ResolveDAPResponse: resolves a pending awaited DAP request when `Message` is a DAP `response` carrying `request_seq`; returns whether a waiter existed

/// Resolves a pending awaited DAP request when `Message` is a DAP `response`
/// carrying `request_seq`; returns whether a waiter existed.
#[cfg(not(feature = "ReactorDebug"))]
pub(crate) fn Fn(State: &Arc<ApplicationState>, Message: &Value) -> bool {
	if Message.get("type").and_then(Value::as_str) != Some("response") {
		return false;
	}

	let Some(Seq) = Message.get("request_seq").and_then(Value::as_u64) else {
		return false;
	};

	State.Feature.Debug.ResolvePendingDAPRequest(Seq, Message)
}

/// Resolves a pending awaited DAP request when `Message` is a DAP `response`
/// carrying `request_seq`; returns whether a waiter existed.
///
/// # Reactor mode
///
/// Under `ReactorDebug` this is an `async fn`: resolving removes the sender
/// and delivers the response through the pending-request actor, then awaits
/// the actor's reply. The default-mode signature is synchronous.
#[cfg(feature = "ReactorDebug")]
pub(crate) async fn Fn(State: &Arc<ApplicationState>, Message: &Value) -> bool {
	if Message.get("type").and_then(Value::as_str) != Some("response") {
		return false;
	}

	let Some(Seq) = Message.get("request_seq").and_then(Value::as_u64) else {
		return false;
	};

	State.Feature.Debug.ResolvePendingDAPRequest(Seq, Message).await
}

use std::sync::Arc;

use Common::{
	Debug,
	Debug::ContractDebug as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{
	ApplicationState::State::{
		ApplicationState::StateApplicationState as ApplicationState,
		FeatureState::Runtime::Debug::{
			BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
			DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
		},
	},
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
