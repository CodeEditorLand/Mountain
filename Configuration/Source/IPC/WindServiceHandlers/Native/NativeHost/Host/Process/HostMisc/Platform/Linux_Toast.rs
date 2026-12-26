//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Platform::Linux_Toast::Fn: Linux_Toast

/// Shows a Linux desktop notification through libnotify's `notify-send` and
/// answers whether the helper exited successfully.
#[cfg(target_os = "linux")]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Title:&str,

	Body:&str,
) -> bool {

	let mut Command =
		crate::ProcessManagement::HiddenCommand::Std("notify-send");

	Command.args(["--app-name", "Land", "--", Title]);

	if !Body.is_empty() {
		Command.arg(Body);
	}

	Command.output().is_ok_and(|Output| Output.status.success())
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
