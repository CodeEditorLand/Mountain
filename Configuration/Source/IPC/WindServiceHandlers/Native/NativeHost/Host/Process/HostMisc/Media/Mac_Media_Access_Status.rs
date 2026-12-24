//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Mac_Media_Access_Status::Fn: Mac_Media_Access_Status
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

/// The macOS media-access status: `AVCaptureDevice` for camera/microphone and
/// `CGPreflightScreenCaptureAccess` for screen, through JXA; `unknown` when
/// the bridge cannot answer.
#[cfg(target_os = "macos")]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(MediaType:&str) -> &'static str {
	if MediaType == "screen" {
		let Script = "ObjC.import('CoreGraphics'); $.CGPreflightScreenCaptureAccess() ? 'granted' : 'not-determined'";

		return match super::Run_Osascript_Jxa::Fn(Script).as_deref() {
			Some("granted") => "granted",

			Some(_) => "not-determined",

			None => "unknown",
		};
	}

	let Constant = match MediaType {
		"microphone" => "$.AVMediaTypeAudio",

		"camera" => "$.AVMediaTypeVideo",

		_ => return "unknown",
	};

	let Script = format!(
		"ObjC.import('AVFoundation'); String($.AVCaptureDevice.authorizationStatusForMediaType({Constant}))"
	);

	// JXA is the primary bridge. When it cannot run (automation refused,
	// framework import failed, no JavaScript support), try the same query
	// through the AppleScript ObjC bridge. A missing framework still yields
	// `unknown` rather than a guessed status.
	let Raw = super::Run_Osascript_Jxa::Fn(&Script).or_else(|| {
		let Fallback = format!(
			"use framework \"AVFoundation\"\nreturn (current application's \
			 AVCaptureDevice's authorizationStatusForMediaType:(current \
			 application's {Constant})) as integer"
		);

		super::Run_Osascript_AppleScript::Fn(&Fallback)
	});

	match Raw.as_deref() {
		Some("0") => "not-determined",

		Some("1") => "restricted",

		Some("2") => "denied",

		Some("3") => "granted",

		_ => "unknown",
	}
}
