//! # Mountain::IPC::WindServiceHandlers::NativeHost::IsRunningUnderARM64Translation
//!
//! ## What this is
//!
//! Wire method `nativeHost:isRunningUnderARM64Translation`: on macOS checks
//! `sysctl.proc_translated` (Rosetta 2), cached in a `OnceLock` because
//! translation status is stable for the process lifetime.
//!
//! ## What it refuses
//!
//! - Non-macOS hosts or sysctl failure: returns `false`.

use serde_json::{Value, json};

pub async fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		// sysctl.proc_translated is stable for the process lifetime.
		static Rosetta:std::sync::OnceLock<bool> = std::sync::OnceLock::new();

		let IsTranslated = *Rosetta.get_or_init(|| {
			std::process::Command::new("sysctl")
				.args(["-n", "sysctl.proc_translated"])
				.output()
				.ok()
				.map(|O| String::from_utf8_lossy(&O.stdout).trim() == "1")
				.unwrap_or(false)
		});

		Ok(json!(IsTranslated))
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!(false))
	}
}
