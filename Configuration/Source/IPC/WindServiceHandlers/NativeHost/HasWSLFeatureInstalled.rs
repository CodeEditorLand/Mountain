//! # Mountain::IPC::WindServiceHandlers::NativeHost::HasWSLFeatureInstalled
//!
//! ## What this is
//!
//! Wire method `nativeHost:hasWSLFeatureInstalled`: on Windows checks whether
//! `C:\Windows\System32\wsl.exe` exists.
//!
//! ## What it refuses
//!
//! - Non-Windows hosts: always returns `false`.

use serde_json::{Value, json};

pub async fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "windows")]
	{
		Ok(json!(
			std::path::Path::new("C:\\Windows\\System32\\wsl.exe").exists()
		))
	}

	#[cfg(not(target_os = "windows"))]
	{
		Ok(json!(false))
	}
}
