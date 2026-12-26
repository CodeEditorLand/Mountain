//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HasWSLFeatureInstalled: WSL binary probe
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on Windows returns whether
//!   `C:\Windows\System32\wsl.exe` exists; other hosts return `false`.
//! - Refuses non-Windows hosts when ... returns `false` (mechanism:
//!   `#[cfg(not(target_os = "windows"))]`).
//!
//! ## Limits
//!
//! - Checks only file existence; does not run `wsl` or verify the feature,
//!   version or distribution state.
//! - Always `Ok`, never `Err`.

/// Reports whether `wsl.exe` exists on Windows, `false` elsewhere.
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

use serde_json::{Value, json};
