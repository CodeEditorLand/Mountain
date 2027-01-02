//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::FanOutBreakpointsChanged: emits `sky://debug/breakpointsChanged` and sends the same delta to Cocoon as `$onDidChangeBreakpoints`

/// Emits `sky://debug/breakpointsChanged` and sends the same delta to Cocoon
/// as `$onDidChangeBreakpoints`.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Added: Vec<Value>,

	Removed: Vec<Value>,
) {
	let Delta = json!({
		"added": Added,
		"changed": [],
		"removed": Removed,
	});

	// Sky renderer event (not a Cocoon protocol wire): stays on the direct
	// `emit` path and a failed emit is logged rather than silently discarded.
	M!(Environment.ApplicationHandle.emit(
		Common::IPC::SkyEvent::Enum::DebugBreakpointsChanged.AsStr(),

		Delta.clone(),
	) |> Best_Effort(|Error| dev_log!(
			"debug",

			"warn: [DebugProvider] breakpointsChanged Sky emit failed: {}",

			Error
		)));

	if let Err(Error) = {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		"$onDidChangeBreakpoints".to_string(),
		Delta,
	)
	.await
	{
		dev_log!(
			"debug",
			"warn: [DebugProvider] breakpoint fan-out failed: {:?}",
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
