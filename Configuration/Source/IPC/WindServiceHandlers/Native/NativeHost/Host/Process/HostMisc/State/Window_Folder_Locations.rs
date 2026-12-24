//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::State::Window_Folder_Locations::Fn: Window_Folder_Locations
//!

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };

/// Folder locations reported by `Set_Window_Folder_Location`, keyed by window.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn() -> &'static Mutex<BTreeMap<String, Value>> {
	static Locations:OnceLock<Mutex<BTreeMap<String, Value>>> = OnceLock::new();

	Locations.get_or_init(|| Mutex::new(BTreeMap::new()))
}
