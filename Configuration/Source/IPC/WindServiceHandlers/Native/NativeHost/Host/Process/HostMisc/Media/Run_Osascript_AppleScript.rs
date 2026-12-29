//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Run_Osascript_AppleScript::Fn: Run_Osascript_AppleScript

/// Runs an AppleScript through `osascript -e` and returns its trimmed stdout,
/// or `None` when `osascript` fails. Used as the ObjC-bridge fallback when a
/// JXA script cannot run.
#[cfg(target_os = "macos")]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Script:&str,
) -> Option<String> {
	let Output = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::New("osascript")
			.With_Arguments(["-e", Script]),
		&Hosted::Process::Cancellation::New(),
	)
	.ok()?;

	if !Output.Success {
		return None;
	}

	Some(Output.Stdout.Text().trim().to_string())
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
