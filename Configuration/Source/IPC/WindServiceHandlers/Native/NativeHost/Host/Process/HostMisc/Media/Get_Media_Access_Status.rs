//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Get_Media_Access_Status::Fn: Get_Media_Access_Status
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

/// `nativeHost:getMediaAccessStatus(mediaType)`: validates the media type and
/// reports the platform's capture permission status.
///
/// # Errors
///
/// Returns `Err` when `Arguments[0]` is not `microphone`, `camera` or
/// `screen`.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let MediaType =
		Arguments.first().and_then(Value::as_str).unwrap_or("").to_lowercase();

	match MediaType.as_str() {
		"microphone" | "camera" | "screen" => {},

		_ => {
			return Err(format!(
				"nativeHost:getMediaAccessStatus: unknown media type '{MediaType}' (expected microphone, camera or screen)"
			));
		},
	}

	#[cfg(target_os = "macos")]
	{
		Ok(json!(super::Mac_Media_Access_Status::Fn(&MediaType)))
	}

	#[cfg(not(target_os = "macos"))]
	{
		// Windows and Linux have no per-app screen/microphone capture gate; the
		// OS handles capture without an application-level permission.
		let _ = MediaType;

		Ok(json!("granted"))
	}
}
