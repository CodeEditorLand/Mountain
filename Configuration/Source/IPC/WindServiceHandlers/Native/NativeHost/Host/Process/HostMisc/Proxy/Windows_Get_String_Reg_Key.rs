//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Get_String_Reg_Key::Fn: Windows_Get_String_Reg_Key

/// `nativeHost:windowsGetStringRegKey(hive, path, name)`: reads a string
/// registry value through `reg query` on Windows; answers `null` for a missing
/// key/value or a non-string value. The workbench native-host proxy prepends a
/// `windowId`, so the hive is located by value rather than by fixed position.
///
/// # Errors
///
/// Returns `Err` on a non-Windows host, an unknown hive, or an empty path or
/// value name.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	#[cfg(windows)]
	{
		let HiveIndex = Arguments
			.iter()
			.position(|Arg| {
				matches!(
					Arg.as_str().map(str::to_ascii_uppercase).as_deref(),
					Some(
						"HKEY_CURRENT_USER"
							| "HKCU"
							| "HKEY_LOCAL_MACHINE"
							| "HKLM"
							| "HKEY_CLASSES_ROOT"
							| "HKCR"
							| "HKEY_USERS"
							| "HKU"
							| "HKEY_CURRENT_CONFIG"
							| "HKCC"
					)
				)
			})
			.unwrap_or(0);

		let Hive =
			Arguments.get(HiveIndex).and_then(Value::as_str).unwrap_or("");

		let Path =
			Arguments.get(HiveIndex + 1).and_then(Value::as_str).unwrap_or("");

		let Name =
			Arguments.get(HiveIndex + 2).and_then(Value::as_str).unwrap_or("");

		let HiveUpper = Hive.to_ascii_uppercase();

		let Root = match HiveUpper.as_str() {
			"HKEY_CURRENT_USER" | "HKCU" => "HKCU",

			"HKEY_LOCAL_MACHINE" | "HKLM" => "HKLM",

			"HKEY_CLASSES_ROOT" | "HKCR" => "HKCR",

			"HKEY_USERS" | "HKU" => "HKU",

			"HKEY_CURRENT_CONFIG" | "HKCC" => "HKCC",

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

		let Output = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("reg").With_Arguments([
				"query",
				Target.as_str(),
				"/v",
				Name,
			]),
			&Hosted::Process::Cancellation::New(),
		)
		.map_err(|Error| {
			format!(
				"nativeHost:windowsGetStringRegKey: running reg query failed: {Error}"
			)
		})?;

		if !Output.Success {
			// `reg query` exits non-zero when the key or value does not exist;
			// the workbench treats that as an absent value.
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"NativeHost:WindowsGetStringRegKey:Absent",
				),
			);
		}

		let Text = Output.Stdout.Text();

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

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };
