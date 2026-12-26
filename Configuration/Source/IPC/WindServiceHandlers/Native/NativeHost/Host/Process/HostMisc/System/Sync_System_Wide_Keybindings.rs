//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::System::Sync_System_Wide_Keybindings::Fn: Sync_System_Wide_Keybindings

/// `nativeHost:syncSystemWideKeybindings(keybindings)`: this host registers no
/// global shortcuts, so every requested binding is reported as failed.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let mut Failed:Vec<Value> = Vec::new();

	for Each in {
		let Eliminated:Vec<Value> = Arguments
			.first()
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		Eliminated
	} {
		let Label = Each
			.get("userSettingsLabel")
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())
			.or_else(|| Each.get("accelerator").and_then(Value::as_str))
			.unwrap_or("");

		if !Label.is_empty() {
			Failed.push(Value::String(Label.to_string()));
		}
	}

	Ok(json!({ "failed": Failed }))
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
