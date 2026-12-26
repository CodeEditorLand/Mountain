//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::CommandIDOf: fn

/// Reads the command id from a string or `{ id }` command value.
pub(crate) fn Fn(Command:&Option<Value>) -> Option<String> {

	match Command {
		Some(Value::String(Text)) => Some(Text.clone()),

		Some(Value::Object(Object)) => {
			Object.get("id").and_then(Value::as_str).map(str::to_string)
		},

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
