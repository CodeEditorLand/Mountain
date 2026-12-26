//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Notification::Show_Toast::Fn: Show_Toast

/// `nativeHost:showToast(options)`: on macOS, Windows and Linux dispatches a
/// native notification and tracks the toast id; elsewhere reports unsupported.
pub async fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let Options = Arguments.first().cloned().unwrap_or(Value::Null);

	let ID =
		Options.get("id").and_then(Value::as_str).unwrap_or("").to_string();

	let Title =
		Options.get("title").and_then(Value::as_str).unwrap_or("").to_string();

	let Body =
		Options.get("body").and_then(Value::as_str).unwrap_or("").to_string();

	// macOS, Windows and Linux: an empty title is acknowledged without invoking
	// the notification helper, so no banner is shown for an empty toast.
	#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
	{
		if Title.is_empty() {
			return Ok(json!({ "clicked": false, "supported": true }));
		}

		let Supported = super::Dispatch_Toast::Fn(&Title, &Body);

		if Supported && !ID.is_empty() {
			let mut Guard = super::super::State::Lock_Map::Fn(
				super::super::State::Live_Toasts::Fn(),
			);

			if !Guard.iter().any(|Known| Known == &ID) {
				Guard.push(ID);
			}
		}

		Ok(json!({ "clicked": false, "supported": Supported }))
	}

	#[cfg(all(
		not(target_os = "macos"),
		not(windows),
		not(target_os = "linux")
	))]
	{
		let _ = (ID, Title, Body);

		Ok(json!({ "clicked": false, "supported": false }))
	}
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
