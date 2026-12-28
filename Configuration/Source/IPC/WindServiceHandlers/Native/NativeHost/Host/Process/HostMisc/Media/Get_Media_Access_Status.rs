//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Get_Media_Access_Status::Fn: Get_Media_Access_Status

/// `nativeHost:getMediaAccessStatus(mediaType)`: validates the media type and
/// reports the platform's capture permission status.
///
/// On macOS it asks AVFoundation/CoreGraphics; on Windows it reads the
/// per-user `CapabilityAccessManager\ConsentStore` value for microphone and
/// camera (`webcam`) and answers `"granted"` for screen; on Linux it answers
/// `"granted"` (no per-app capture gate).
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

	#[cfg(target_os = "windows")]
	{
		Ok(json!(super::Windows_Media_Access_Status::Fn(&MediaType)))
	}

	#[cfg(not(any(target_os = "macos", target_os = "windows")))]
	{
		// Linux has no per-app screen/microphone capture gate; the OS handles
		// capture without an application-level permission.
		let _ = MediaType;

		Ok(json!("granted"))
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
