//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::FanOutActiveDebugSession: sends `ExtHostDebugService.$acceptDebugSessionActiveChanged` for the given session DTO (or `null` when no session is focused)

/// Sends `ExtHostDebugService.$acceptDebugSessionActiveChanged` for the given
/// session DTO (or `null` when no session is focused).
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	SessionDTO: Option<Value>,

	TargetSideCarHint: Option<String>,
) {
	let TargetSideCar = SessionDTO
		.as_ref()
		.and_then(|DTO| DTO.get("id").and_then(Value::as_str))
		.and_then(|ID| {
			Environment.ApplicationState.Feature.Debug.GetDebugSession(ID)
		})
		.map(|Session| Session.Body.SideCarIdentifier)
		.or(TargetSideCarHint)
		.unwrap_or_else(|| "cocoon-main".to_string());

	let Method = format!(
		"{}$acceptDebugSessionActiveChanged",
		Target::Enum::ExtHostDebugService.GetTargetPrefix()
	);

	if let Err(Error) = {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(TargetSideCar, Method, json!([SessionDTO]))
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
