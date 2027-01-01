//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::State::Window_Folder_Locations::Fn: Window_Folder_Locations

/// Folder locations reported by `Set_Window_Folder_Location`, keyed by window.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn()
-> &'static Mutex<BBTreeMap<String, Value>> {
	static Locations: OnceLock<Mutex<BBTreeMap<String, Value>>> =
		OnceLock::new();

	Locations.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::{io::Write, path::PathBuf, sync::{Mutex, OnceLock}};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };

use bbtree::unsync::BBTreeMap;
