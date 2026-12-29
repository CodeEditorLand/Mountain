//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Notification::Dispatch_Toast::Fn: Dispatch_Toast

/// Whether `Title`/`Body` were handed to a native notification mechanism.
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Title:&str,

	Body:&str,
) -> bool {
	#[cfg(target_os = "macos")]
	{
		let Script = match Body.is_empty() {
			true => {
				format!(
					"display notification \"\" with title \"{}\"",
					super::super::Platform::AppleScript_Escape::Fn(Title)
				)
			},

			false => {
				format!(
					"display notification \"{}\" with title \"{}\"",
					super::super::Platform::AppleScript_Escape::Fn(Body),
					super::super::Platform::AppleScript_Escape::Fn(Title)
				)
			},
		};

		Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("osascript")
				.With_Arguments(["-e", Script.as_str()]),
			&Hosted::Process::Cancellation::New(),
		)
		.is_ok()
	}

	#[cfg(windows)]
	{
		super::super::Platform::Windows_Toast::Fn(Title, Body)
	}

	#[cfg(target_os = "linux")]
	{
		super::super::Platform::Linux_Toast::Fn(Title, Body)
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
