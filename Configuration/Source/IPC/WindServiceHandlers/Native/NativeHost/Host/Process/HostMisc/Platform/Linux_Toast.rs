//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Platform::Linux_Toast::Fn: Linux_Toast

/// Shows a Linux desktop notification through libnotify's `notify-send` and
/// answers whether the helper exited successfully.
#[cfg(target_os = "linux")]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Title:&str,

	Body:&str,
) -> bool {
	let mut Arguments:Vec<String> = vec![
		String::from("--app-name"),
		String::from("Land"),
		String::from("--"),
		Title.to_string(),
	];

	if !Body.is_empty() {
		Arguments.push(Body.to_string());
	}

	Hosted::Process::Run::Block(
		&Hosted::Process::Specification::New("notify-send")
			.With_Arguments(Arguments),
		&Hosted::Process::Cancellation::New(),
	)
	.is_ok_and(|Output| Output.Success)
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
