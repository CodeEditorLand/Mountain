//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Request_Screen_Capture_Access::Fn: Request_Screen_Capture_Access
//!

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};

/// `nativeHost:requestScreenCaptureAccess`: always answers `true` without
/// issuing a TCC prompt.
pub fn Fn() -> Result<Value, String> {
	Ok(json!(true))
}
