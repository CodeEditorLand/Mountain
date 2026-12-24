//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Resolve_Proxy_With_Package::Fn: Resolve_Proxy_With_Package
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

/// `nativeHost:resolveProxyWithPackage(url)`: resolves the macOS system proxy
/// list for `Arguments[0]` through `scutil --proxy`.
///
/// # Errors
///
/// Returns `Err` when `scutil` fails or this host is not macOS.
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

	#[cfg(not(target_os = "macos"))]
	{
		let _ = Arguments;

		Err(String::from(
			"nativeHost:resolveProxyWithPackage is only supported on macOS",
		))
	}
}
