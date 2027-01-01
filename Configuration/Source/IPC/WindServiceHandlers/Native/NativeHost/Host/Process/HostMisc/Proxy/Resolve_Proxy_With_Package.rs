//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Resolve_Proxy_With_Package::Fn: Resolve_Proxy_With_Package

/// `nativeHost:resolveProxyWithPackage(url)`: resolves the system proxy list
/// for `Arguments[0]`.
///
/// On macOS it parses `scutil --proxy`; on Windows it resolves the proxy
/// environment variables first and then the per-user IE/WinINET registry
/// settings (honouring `ProxyOverride`), answering Chromium-style entries.
///
/// # Errors
///
/// Returns `Err` when `scutil` fails or this host is neither macOS nor
/// Windows.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		Ok(json!(super::Proxy_Entries::Fn(
			&super::Scutil_Proxy_Fields::Fn(&super::Scutil_Proxy_Output::Fn()?),

			&Arguments
				.first()
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		)))
	}

	#[cfg(target_os = "windows")]
	{
		let Rows = super::Reg_Query_Key::Fn(
			"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet \
			 Settings",
		)
		.unwrap_or_default();

		let Settings = super::Windows_Proxy_Settings::Settings_From_Rows(&Rows);

		let Env:BBTreeMap<String, String> =
			Hosted::Environment::Read::Vars().into_iter().collect();

		Ok(json!(super::Windows_Proxy_Settings::Entries(
			&Settings,

			&Env,

			&Arguments
				.first()
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		)))
	}

	#[cfg(not(any(target_os = "macos", target_os = "windows")))]
	{
		let _ = Arguments;

		Err(String::from(
			"nativeHost:resolveProxyWithPackage is only supported on macOS and \
			 Windows",
		))
	}
}

use std::{io::Write, path::PathBuf, sync::{Mutex, OnceLock}};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };

use bbtree::unsync::BBTreeMap;
