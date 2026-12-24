//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::ResolveDapResponse: leaf

/// Resolves a pending awaited DAP request when `Message` is a DAP `response`
/// carrying `request_seq`; returns whether a waiter existed.
pub(crate) fn Fn(
	State:&Arc<ApplicationState>,

	Message:&Value,
) -> bool {
	if Message.get("type").and_then(Value::as_str) != Some("response") {
		return false;
	}

	let Some(Seq) = Message.get("request_seq").and_then(Value::as_u64) else {
		return false;
	};

	State.Feature.Debug.ResolvePendingDapRequest(Seq, Message)
}

use std::sync::Arc;
use Common::{
	Debug,
	Debug::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct as BreakpointEntry,
	ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct as DebugSessionEntry,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
