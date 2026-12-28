//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Window::Window_Key::Fn: Window_Key

/// The window key of a per-window setter call: `options.targetWindowId` (the
/// last object argument that carries one), a numeric `Arguments[0]` window id,
/// or `"main"`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Arguments:&[Value],
) -> String {

	let mut Key:Option<String> = None;

	for Each in Arguments {
		if let Some(Options) = Each.as_object() {
			if let Some(ID) = Options.get("targetWindowId") {
				match ID {
					Value::Number(Number) => {
						Key = Some(format!("window-{Number}"));
					},

					Value::String(Text) if !Text.is_empty() => {
						Key = Some(Text.clone());
					},

					_ => {},
				}
			}
		}
	}

	if let Some(Key) = Key {
		return Key;
	}

	if let Some(Value::Number(Number)) = Arguments.first() {
		return format!("window-{Number}");
	}

	String::from("main")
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
