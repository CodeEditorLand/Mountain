//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::IsStandardDAPEvent: returns whether `EventName` is a DAP event the workbench's raw debug session handles itself (and therefore not a custom session event)

/// Returns whether `EventName` is a DAP event the workbench's raw debug
/// session handles itself (and therefore not a custom session event).
pub(crate) fn Fn(EventName: &str) -> bool {
	matches!(
		EventName,
		"initialized"
			| "loadedSource"
			| "capabilities"
			| "stopped"
			| "continued"
			| "thread"
			| "output"
			| "breakpoint"
			| "terminated"
			| "exited"
			| "progressStart"
			| "progressUpdate"
			| "progressEnd"
			| "invalidated"
			| "memory"
			| "process"
			| "module"
	)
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
