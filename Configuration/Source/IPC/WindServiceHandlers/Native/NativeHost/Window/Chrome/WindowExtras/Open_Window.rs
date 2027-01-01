//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Open_Window::Fn: Open_Window

/// `nativeHost:openWindow`: delegates to `OpenAuxiliaryWindow::Fn::Fn` to open
/// a new workbench window at the main window's URL.
///
/// # Errors
///
/// Propagates `OpenAuxiliaryWindow::Fn::Fn`'s error when the main window is
/// missing, its URL is unreadable, or the window build fails.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle<Wry>,
) -> Result<Value, String> {

	super::super::super::OpenAuxiliaryWindow::Fn::Fn(ApplicationHandle).await
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
