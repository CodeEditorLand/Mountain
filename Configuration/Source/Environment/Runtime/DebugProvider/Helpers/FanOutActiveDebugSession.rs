//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::FanOutActiveDebugSession: leaf

/// Sends `ExtHostDebugService.$acceptDebugSessionActiveChanged` for the given
/// session DTO (or `null` when no session is focused).
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	SessionDto:Option<Value>,

	TargetSideCarHint:Option<String>,
) {
	let TargetSideCar = SessionDto
		.as_ref()
		.and_then(|Dto| Dto.get("id").and_then(Value::as_str))
		.and_then(|ID| {
			Environment.ApplicationState.Feature.Debug.GetDebugSession(ID)
		})
		.map(|Session| Session.SideCarIdentifier)
		.or(TargetSideCarHint)
		.unwrap_or_else(|| "cocoon-main".to_string());

	let IPCProvider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let Method = format!(
		"{}$acceptDebugSessionActiveChanged",
		Target::Enum::ExtHostDebugService.GetTargetPrefix()
	);

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(TargetSideCar, Method, json!([SessionDto]))
		.await
	{
		dev_log!(
			"debug",
			"warn: [DebugProvider] active session fan-out failed: {:?}",
			Error
		);
	}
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
