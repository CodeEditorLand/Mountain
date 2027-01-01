//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Show_Window::Fn: Show_Window

/// `nativeHost:showWindow`: shows and focuses the main window and returns
/// `null`; no-op when no `main` window exists.
pub fn Fn(ApplicationHandle:&AppHandle) -> Result<Value, String> {

	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		let _ = Window.show();

		let _ = Window.set_focus();
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:WindowExtras",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
