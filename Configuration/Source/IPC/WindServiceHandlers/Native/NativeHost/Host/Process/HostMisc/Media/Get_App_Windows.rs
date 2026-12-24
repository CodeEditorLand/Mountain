//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Get_App_Windows::Fn: Get_App_Windows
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

/// `nativeHost:getAppWindows`: on Windows lists other applications' visible
/// main windows; elsewhere the platform picker is the supported shape.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let _ = Arguments;

	#[cfg(windows)]
	{
		if let Some(Windows) = super::Windows_App_Windows::Fn() {
			return Ok(json!({ "kind": "windows", "windows": Windows }));
		}
	}

	Ok(json!({ "kind": "systemPicker" }))
}
