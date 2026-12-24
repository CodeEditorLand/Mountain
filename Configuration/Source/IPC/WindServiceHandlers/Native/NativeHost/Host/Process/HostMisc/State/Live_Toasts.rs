//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::State::Live_Toasts::Fn: Live_Toasts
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

/// Live toast ids recorded by `Show_Toast` and cleared by `Clear_Toast` or
/// `Clear_Toasts`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn() -> &'static Mutex<Vec<String>> {
	static Live:OnceLock<Mutex<Vec<String>>> = OnceLock::new();

	Live.get_or_init(|| Mutex::new(Vec::new()))
}
