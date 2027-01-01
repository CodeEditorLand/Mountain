//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Get_Zoom::Fn: Get_Zoom

/// `window:getZoom()`: returns the VS Code zoom level recorded in the
/// workspace `WindowStateDTO`.
pub fn Fn(
	_ApplicationHandle: &AppHandle,

	RunTime: &Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	Ok(json!(
		RunTime
			.Environment
			.ApplicationState
			.Workspace
			.GetWindowState()
			.ZoomLevel
	))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
