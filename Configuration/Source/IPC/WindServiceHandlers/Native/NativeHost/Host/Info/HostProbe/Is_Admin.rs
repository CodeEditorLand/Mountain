//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Is_Admin::Fn: Is_Admin

/// `nativeHost:isAdmin`: whether the process runs as root (`id -u` == 0).
pub fn Fn() -> Result<Value, String> {

	#[cfg(unix)]
	{
		let Output = crate::ProcessManagement::HiddenCommand::Std("id")
			.arg("-u")
			.output();

		match Output {
			Ok(Output) => {
				Ok(json!(String::from_utf8_lossy(&Output.stdout).trim() == "0"))
			},

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(not(unix))]
	{
		Ok(json!(false))
	}
}

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};
