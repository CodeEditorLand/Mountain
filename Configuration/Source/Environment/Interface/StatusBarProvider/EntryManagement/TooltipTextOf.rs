//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::TooltipTextOf: reads a plain-string tooltip; markdown tooltips are omitted

/// Reads a plain-string tooltip; markdown tooltips are omitted.
pub(crate) fn Fn(Tooltip: &Option<Value>) -> Option<String> {
	match Tooltip {
		Some(Value::String(Text)) => Some(Text.clone()),

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	StatusBar::DTO::StatusBarDTORow,
};
use serde_json::{Value, json};
use tauri::Emitter;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
