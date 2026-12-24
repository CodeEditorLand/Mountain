//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Window::Handle_Title_Double_Click::Fn: Handle_Title_Double_Click
//!

/// `nativeHost:handleTitleDoubleClick`: toggles the main window's maximise
/// state, matching the platform title-bar double-click.
pub fn Fn(
	ApplicationHandle:&AppHandle,
) -> Result<Value, String> {
	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		match Window.is_maximized() {
			Ok(true) => {
				let _ = Window.unmaximize();
			},

			_ => {
				let _ = Window.maximize();
			},
		}
	}

	Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::Struct::New("NativeHost:HostMisc"))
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
