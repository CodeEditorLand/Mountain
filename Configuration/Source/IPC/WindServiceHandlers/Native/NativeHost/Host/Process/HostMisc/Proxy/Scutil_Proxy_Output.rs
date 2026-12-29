//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Scutil_Proxy_Output::Fn: Scutil_Proxy_Output

/// Runs `scutil --proxy` and returns its stdout.
#[cfg(target_os = "macos")]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn()
-> Result<String, String> {
	let Output = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::New("scutil")
			.With_Arguments(["--proxy"]),
		&Hosted::Process::Cancellation::New(),
	)
	.map_err(|Error| {
		format!("nativeHost: running scutil --proxy failed: {Error}")
	})?;

	if !Output.Success {
		return Err(format!(
			"nativeHost: scutil --proxy exited with {:?}",
			Output.ExitCode
		));
	}

	Ok(Output.Stdout.Text())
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
