//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Windows_App_Windows::Fn: Windows_App_Windows

/// Enumerates visible top-level application windows on Windows through
/// PowerShell; `None` when the script fails.
#[cfg(windows)]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn()
-> Option<Vec<Value>> {
	let OwnPID = std::process::id();

	// The script returns one row per visible titled top-level window in
	// `EnumWindows` order. Each row is
	// `hwnd\x1fpid\x1fleft\x1ftop\x1fwidth\x1fheight\x1ftitle` and is turned
	// into the `INativeAppWindow` JSON shape in PowerShell so the title and
	// icon never pass through a shell command line.
	let Script = include_str!("ListWindows.ps1")
		.trim_end()
		.replace("__OWN__", &OwnPID.to_string());

	let Output = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::New("powershell")
			.With_Arguments([
				"-NoProfile",
				"-NonInteractive",
				"-Command",
				Script.as_str(),
			]),
		&Hosted::Process::Cancellation::New(),
	)
	.ok()?;

	if !Output.Success {
		return None;
	}

	let Text = Output.Stdout.Text().trim().to_string();

	if Text.is_empty() {
		return Some(Vec::new());
	}

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	let Rows = match Parsed {
		Value::Array(Rows) => Rows,

		Value::Object(_) => vec![Parsed],

		_ => return None,
	};

	let mut Windows:Vec<Value> = Vec::new();

	for Row in Rows {
		let SourceID = Row
			.get("sourceId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if SourceID.is_empty() {
			continue;
		}

		let mut Entry = json!({
			"sourceId": SourceID,
			"title": Row.get("title").and_then(Value::as_str).unwrap_or(""),
		});

		if let Some(Bounds) = Row.get("bounds").filter(|Each| Each.is_object())
		{
			Entry["bounds"] = Bounds.clone();
		}

		if let Some(Icon) = Row.get("iconDataURL").and_then(Value::as_str) {
			if !Icon.is_empty() {
				Entry["iconDataURL"] = json!(Icon);
			}
		}

		Windows.push(Entry);
	}

	Some(Windows)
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
