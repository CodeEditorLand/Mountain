//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::IsStandardDapEvent: leaf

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
/// Returns whether `EventName` is a DAP event the workbench's raw debug
/// session handles itself (and therefore not a custom session event).
pub(in crate::Environment::Runtime::DebugProvider) fn Fn(EventName:&str) -> bool {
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
