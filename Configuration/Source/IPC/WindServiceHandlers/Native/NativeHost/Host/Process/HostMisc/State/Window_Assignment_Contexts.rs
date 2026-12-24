//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::State::Window_Assignment_Contexts::Fn: Window_Assignment_Contexts
//!

/// Telemetry assignment contexts reported by `Set_Window_Assignment_Context`,
/// keyed by window.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn() -> &'static Mutex<BTreeMap<String, Value>> {
	static Contexts:OnceLock<Mutex<BTreeMap<String, Value>>> = OnceLock::new();

	Contexts.get_or_init(|| Mutex::new(BTreeMap::new()))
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
