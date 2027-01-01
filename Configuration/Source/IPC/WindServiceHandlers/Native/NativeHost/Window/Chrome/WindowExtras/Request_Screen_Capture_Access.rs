//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Request_Screen_Capture_Access::Fn: Request_Screen_Capture_Access

/// `nativeHost:requestScreenCaptureAccess`: on macOS asks CoreGraphics for
/// screen-capture access (`CGRequestScreenCaptureAccess`, which shows the TCC
/// prompt when undetermined) and returns whether access is granted; Windows
/// and Linux have no per-app capture gate and answer `true`.
pub fn Fn() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		#[link(name = "CoreGraphics", kind = "framework")]
		unsafe extern "C" {
			fn CGRequestScreenCaptureAccess() -> bool;
		}

		Ok(json!(unsafe { CGRequestScreenCaptureAccess() }))
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!(true))
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
