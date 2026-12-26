//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::System::Sync_System_Wide_Keybindings::Fn: Sync_System_Wide_Keybindings

/// `nativeHost:syncSystemWideKeybindings(keybindings)`: this host registers no
/// global shortcuts, so every requested binding is reported as failed.
///
/// A global hotkey would need a renderer event channel that the workbench
/// bridge does not define (no `sky://` shortcut channel exists in
/// `Element/Sky`'s generated channel table), so registering one would swallow
/// the key system-wide without an action. Every non-empty `userSettingsLabel`
/// (or `accelerator` when the label is empty) is returned in `failed`.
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

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::Fn as Sync;

	#[test]
	fn Reports_Every_Requested_Binding_As_Failed() {
		let Result_ = Sync(&[json!([
			{ "accelerator": "CmdOrCtrl+Shift+L", "userSettingsLabel": "Show Land" },

			{ "accelerator": "Alt+Space" },

			{ "userSettingsLabel": "" }
		])])
		.unwrap();

		assert_eq!(Result_, json!({ "failed": ["Show Land", "Alt+Space"] }));
	}

	#[test]
	fn Empty_Or_Missing_List_Reports_No_Failures() {
		assert_eq!(Sync(&[]).unwrap(), json!({ "failed": [] }));

		assert_eq!(Sync(&[json!([])]).unwrap(), json!({ "failed": [] }));

		assert_eq!(Sync(&[json!({})]).unwrap(), json!({ "failed": [] }));
	}
}
