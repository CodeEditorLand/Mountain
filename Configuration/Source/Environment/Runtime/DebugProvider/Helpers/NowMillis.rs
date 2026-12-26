//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::NowMillis: leaf

/// Current wall-clock time in milliseconds since the Unix epoch.
pub(crate) fn Fn() -> u64 {

	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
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

use crate::{
	ApplicationState::State::{
		ApplicationState::Struct as ApplicationState,
		FeatureState::Runtime::Debug::{
			BreakpointEntry::Struct as BreakpointEntry,
			DebugSessionEntry::Struct as DebugSessionEntry,
		},
	},
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
