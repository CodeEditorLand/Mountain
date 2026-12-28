//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::System::Tracing::Fn: Tracing

/// `nativeHost:startTracing(categories, options?)` / `stopTracing`: no
/// content-tracing backend records a renderer trace, so a start is refused
/// explicitly and a stop with no session is acknowledged.
pub fn Fn(Command:&str, Arguments:&[Value]) -> Result<Value, String> {

	match Command {
		"nativeHost:startTracing" => {
			let Categories =
				Arguments.first().and_then(Value::as_str).unwrap_or("");

			Err(format!(
				"nativeHost:startTracing is not supported by this host: no content-tracing backend records renderer traces (categories='{Categories}')"
			))
		},

		"nativeHost:stopTracing" => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"NativeHost:HostMisc",
				),
			)
		},

		_ => Err(format!("nativeHost: unknown tracing command '{Command}'")),
	}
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
