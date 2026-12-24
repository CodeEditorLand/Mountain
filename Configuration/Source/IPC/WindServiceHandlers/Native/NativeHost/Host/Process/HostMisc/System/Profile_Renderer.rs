//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::System::Profile_Renderer::Fn: Profile_Renderer
//!

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };

/// `nativeHost:profileRenderer(session, duration)`: no V8 CPU-profiling
/// backend is attached to the webview, so the request is refused explicitly.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let Session = Arguments.first().and_then(Value::as_str).unwrap_or("");

	let Duration = Arguments.get(1).and_then(Value::as_u64).unwrap_or(0);

	Err(format!(
		"nativeHost:profileRenderer is not supported by this host: no V8 CPU-profiling backend is attached to the webview (session='{Session}', duration={Duration})"
	))
}
