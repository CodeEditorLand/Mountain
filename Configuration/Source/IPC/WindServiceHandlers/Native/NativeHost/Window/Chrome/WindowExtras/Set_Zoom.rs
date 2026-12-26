//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Set_Zoom::Fn: Set_Zoom

/// `window:setZoom(level)`: applies a VS Code zoom level to the main webview
/// and records it in the workspace window state.
///
/// # Errors
///
/// Returns `Err` when the level is missing/non-numeric/non-finite, outside the
/// `WindowStateDTO` range, no `main` window exists, or the webview refuses the
/// zoom factor.
///
/// # Reactor mode
///
/// Under `ReactorWorkspaceState` this is an `async fn`: it awaits the
/// `SetWindowState` write through the workspace reactor. The default mode
/// signature is synchronous.
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub fn Fn(
	ApplicationHandle:&AppHandle,

	RunTime:&Arc<ApplicationRunTime>,

	Arguments:&[Value],
) -> Result<Value, String> {

	let Level = Arguments
		.first()
		.and_then(Value::as_f64)
		.ok_or_else(|| "window:setZoom: level must be a number".to_string())?;

	if !Level.is_finite() {
		return Err("window:setZoom: level must be finite".to_string());
	}

	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Err("window:setZoom: main window not found".to_string());
		},
	};

	let mut State =
		RunTime.Environment.ApplicationState.Workspace.GetWindowState();

	State.SetZoomLevel(Level)?;

	Window
		.set_zoom(1.2f64.powf(Level))
		.map_err(|Error| format!("window:setZoom: {Error}"))?;

	RunTime.Environment.ApplicationState.Workspace.SetWindowState(State);

	Ok(json!(Level))
}

/// `ReactorWorkspaceState` mode: awaits the workspace window-state write.
#[cfg(feature = "ReactorWorkspaceState")]
pub async fn Fn(
	ApplicationHandle:&AppHandle,

	RunTime:&Arc<ApplicationRunTime>,

	Arguments:&[Value],
) -> Result<Value, String> {

	let Level = Arguments
		.first()
		.and_then(Value::as_f64)
		.ok_or_else(|| "window:setZoom: level must be a number".to_string())?;

	if !Level.is_finite() {
		return Err("window:setZoom: level must be finite".to_string());
	}

	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Err("window:setZoom: main window not found".to_string());
		},
	};

	let mut State =
		RunTime.Environment.ApplicationState.Workspace.GetWindowState();

	State.SetZoomLevel(Level)?;

	Window
		.set_zoom(1.2f64.powf(Level))
		.map_err(|Error| format!("window:setZoom: {Error}"))?;

	RunTime.Environment.ApplicationState.Workspace.SetWindowState(State).await;

	Ok(json!(Level))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
