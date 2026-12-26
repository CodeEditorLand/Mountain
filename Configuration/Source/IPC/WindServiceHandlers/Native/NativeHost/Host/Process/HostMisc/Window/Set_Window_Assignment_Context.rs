//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Window::Set_Window_Assignment_Context::Fn: Set_Window_Assignment_Context

/// `nativeHost:setWindowAssignmentContext(context, options?)`: records the
/// window's telemetry assignment context in the process-local map; an absent
/// or empty context clears it.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let Key = super::Window_Key::Fn(Arguments);

	let Payload = super::Window_Payload::Fn(Arguments);

	let mut Guard = super::super::State::Lock_Map::Fn(
		super::super::State::Window_Assignment_Contexts::Fn(),
	);

	match Payload.as_str() {
		Some(Text) if !Text.is_empty() => {
			Guard.insert(Key, Value::String(Text.to_string()));
		},

		_ => {
			Guard.remove(&Key);
		},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("NativeHost:HostMisc"),
	)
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
