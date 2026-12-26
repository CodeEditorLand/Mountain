//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Window::Set_Window_Ignore_Mouse_Events::Fn: Set_Window_Ignore_Mouse_Events

/// `nativeHost:setWindowIgnoreMouseEvents(ignore)`: forwards to Tauri's
/// cursor-event toggle on the main window.
pub fn Fn(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {

	let Ignore = ArgBool(Arguments, 0);

	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		let _ = Window.set_ignore_cursor_events(Ignore);
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("NativeHost:HostMisc"),
	)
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
