//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Get_String_Reg_Key::Fn: Windows_Get_String_Reg_Key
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

/// `nativeHost:windowsGetStringRegKey(hive, path, name)`: reads a string
/// registry value through `reg query` on Windows; answers `null` for a missing
/// key/value or a non-string value.
///
/// # Errors
///
/// Returns `Err` on a non-Windows host, an unknown hive, or an empty path or
/// value name.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	#[cfg(windows)]
	{
		let Hive = Arguments.first().and_then(Value::as_str).unwrap_or("");

		let Path = Arguments.get(1).and_then(Value::as_str).unwrap_or("");

		let Name = Arguments.get(2).and_then(Value::as_str).unwrap_or("");

		let Root = match Hive {
			"HKEY_CURRENT_USER" => "HKCU",

			"HKEY_LOCAL_MACHINE" => "HKLM",

			"HKEY_CLASSES_ROOT" => "HKCR",

			"HKEY_USERS" => "HKU",

			"HKEY_CURRENT_CONFIG" => "HKCC",

			_ => {
				return Err(format!(
					"nativeHost:windowsGetStringRegKey: unknown registry hive '{Hive}'"
				));
			},
		};

		if Path.is_empty() || Name.is_empty() {
			return Err(String::from(
				"nativeHost:windowsGetStringRegKey requires a registry path and value name",
			));
		}

		let Target = format!("{Root}\\{Path}");

		let Output = std::process::Command::new("reg")
			.args(["query", &Target, "/v", Name])
			.output()
			.map_err(|Error| {
				format!(
					"nativeHost:windowsGetStringRegKey: running reg query failed: {Error}"
				)
			})?;

		if !Output.status.success() {
			// `reg query` exits non-zero when the key or value does not exist;
			// the workbench treats that as an absent value.
			return Ok(Value::Null);
		}

		let Text = String::from_utf8_lossy(&Output.stdout);

		Ok(match super::Reg_Query_Value::Fn(&Text, Name) {
			Some(Value_) => Value::String(Value_),

			None => Value::Null,
		})
	}

	#[cfg(not(windows))]
	{
		let _ = Arguments;

		Err(String::from(
			"nativeHost:windowsGetStringRegKey is only supported on Windows",
		))
	}
}
