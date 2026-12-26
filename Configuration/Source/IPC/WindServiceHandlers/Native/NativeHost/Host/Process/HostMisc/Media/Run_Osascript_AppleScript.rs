//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Run_Osascript_AppleScript::Fn: Run_Osascript_AppleScript

/// Runs an AppleScript through `osascript -e` and returns its trimmed stdout,
/// or `None` when `osascript` fails. Used as the ObjC-bridge fallback when a
/// JXA script cannot run.
#[cfg(target_os = "macos")]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Script:&str,
) -> Option<String> {

	let Output = crate::ProcessManagement::HiddenCommand::Std("osascript")
		.args(["-e", Script])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	Some(String::from_utf8_lossy(&Output.stdout).trim().to_string())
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
