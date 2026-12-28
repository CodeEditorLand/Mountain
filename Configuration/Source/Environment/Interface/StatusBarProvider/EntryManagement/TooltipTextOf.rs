//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::TooltipTextOf: fn

/// Reads a plain-string tooltip; markdown tooltips are omitted.
pub(crate) fn Fn(Tooltip:&Option<Value>) -> Option<String> {

	match Tooltip {
		Some(Value::String(Text)) => Some(Text.clone()),

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	StatusBar::DTO::Struct,
};

use serde_json::{Value, json};

use tauri::Emitter;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};

use crate::dev_log;
