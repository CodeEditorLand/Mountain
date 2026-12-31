//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Is_GPU_Compositing_Enabled::Fn: Is_GPU_Compositing_Enabled

/// `nativeHost:isGPUCompositingEnabled`: always answers `true`; no platform
/// query is made.
pub fn Fn() -> Result<Value, String> { Ok(json!(true)) }

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
