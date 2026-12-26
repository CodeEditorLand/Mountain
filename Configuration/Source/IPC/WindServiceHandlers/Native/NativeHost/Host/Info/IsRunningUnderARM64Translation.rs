//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::IsRunningUnderARM64Translation: Rosetta probe
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on macOS returns whether `sysctl -n
//!   sysctl.proc_translated` prints `1` (process running under Rosetta 2),
//!   cached in a `OnceLock` for the process lifetime; other hosts return
//!   `false`.
//! - `MUST` cache the answer once per process; `MUST NOT` re-query it on later
//!   calls (mechanism: `OnceLock::get_or_init`).
//! - Refuses non-macOS hosts or a sysctl failure when ... returns `false`
//!   (mechanism: `#[cfg]` and `unwrap_or(false)`).
//!
//! ## Limits
//!
//! - Cannot distinguish a sysctl failure from a non-translated process.
//! - Always `Ok`, never `Err`.

/// Reports whether the macOS process runs under Rosetta 2 translation.
pub async fn Fn() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		// sysctl.proc_translated is stable for the process lifetime.
		static Rosetta:std::sync::OnceLock<bool> = std::sync::OnceLock::new();

		Ok(json!(
			(*Rosetta.get_or_init(|| {
				crate::ProcessManagement::HiddenCommand::Std("sysctl")
					.args(["-n", "sysctl.proc_translated"])
					.output()
					.ok()
					.map(|O| String::from_utf8_lossy(&O.stdout).trim() == "1")
					.unwrap_or(false)
			}))
		))
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!(false))
	}
}

use serde_json::{Value, json};
