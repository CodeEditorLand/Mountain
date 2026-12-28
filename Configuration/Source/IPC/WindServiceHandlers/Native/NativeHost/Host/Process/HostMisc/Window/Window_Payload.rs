//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Window::Window_Payload::Fn: Window_Payload

/// The payload of a per-window setter call: `Arguments[1]` when `Arguments[0]`
/// is a numeric window id, otherwise `Arguments[0]`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Arguments:&[Value],
) -> Value {

	match Arguments.first() {
		Some(Value::Number(_)) => {
			Arguments.get(1).cloned().unwrap_or(Value::Null)
		},

		Some(First) => First.clone(),

		None => Value::Null,
	}
}

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };
