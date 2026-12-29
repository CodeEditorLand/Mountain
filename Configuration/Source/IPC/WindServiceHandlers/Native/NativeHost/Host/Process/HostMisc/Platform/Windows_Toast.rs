//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Platform::Windows_Toast::Fn: Windows_Toast

/// Shows a Windows toast for `Title`/`Body` through the WinRT notification API
/// and answers whether the PowerShell script exited successfully.
#[cfg(windows)]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Title:&str,

	Body:&str,
) -> bool {
	let XML = format!(
		"<toast><visual><binding template=\"ToastText02\"><text id=\"1\">{}</text><text id=\"2\">{}</text></binding></visual></toast>",
		super::XML_Escape::Fn(Title),
		super::XML_Escape::Fn(Body)
	);

	let Script = include_str!("ShowToast.ps1")
		.trim_end()
		.replace("__LAND_TOAST_XML__", &XML);

	// `-EncodedCommand` takes UTF-16LE base64, so neither the title nor the
	// XML ever passes through a shell command line.
	let Encoded = STANDARD.encode(
		Script
			.encode_utf16()
			.flat_map(|Unit| Unit.to_le_bytes())
			.collect::<Vec<u8>>(),
	);

	use base64::{Engine as _, engine::general_purpose::STANDARD};

	Hosted::Process::Run::Block(
		&Hosted::Process::Specification::New("powershell").With_Arguments([
			"-NoProfile",
			"-NonInteractive",
			"-EncodedCommand",
			Encoded.as_str(),
		]),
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
