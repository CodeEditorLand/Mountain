//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::IsRunningUnderARM64Translation: Rosetta probe
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on macOS returns whether `sysctl -n
//!   sysctl.proc_translated` prints `1` (process running under Rosetta 2),
//!   cached in a `OnceLock` for the process lifetime; on Windows returns
//!   whether `IsWow64Process2` reports a non-zero process machine emulated on
//!   an ARM64 native machine (x64/ARM64EC code running under ARM64
//!   translation), cached in a `OnceLock`; other hosts return `false`.
//! - `MUST` cache the answer once per process; `MUST NOT` re-query it on later
//!   calls (mechanism: `OnceLock::get_or_init`).
//! - `MUST` return `false` on hosts other than macOS and Windows or when the
//!   platform probe fails (mechanism: `#[cfg]`, `ok != 0` check and
//!   `unwrap_or(false)`).
//!
//! ## Limits
//!
//! - Cannot distinguish a probe failure from a non-translated process.
//! - On Windows, `IsWow64Process2` requires Windows 10 1709 or later; on older
//!   systems the call fails and the answer stays `false`.
//! - Always `Ok`, never `Err`.

/// Reports whether the process runs under Rosetta 2 (macOS) or ARM64
/// translation (Windows).
pub async fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		// sysctl.proc_translated is stable for the process lifetime.
		static Rosetta: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

		Ok(json!(
			(*Rosetta.get_or_init(|| {
				Hosted::Process::Run::Block(
					&Hosted::Process::Specification::Specification::New("sysctl")
						.With_Arguments(["-n", "sysctl.proc_translated"]),
					&Hosted::Process::Cancellation::New(),
				)
				.ok()
				.map(|O| O.Stdout.Text().trim() == "1")
				.unwrap_or(false)
			}))
		))
	}

	#[cfg(target_os = "windows")]
	{
		// IsWow64Process2 is stable for the process lifetime.
		static Translation: std::sync::OnceLock<bool> =
			std::sync::OnceLock::new();

		Ok(json!(
			(*Translation.get_or_init(|| {
				const IMAGE_FILE_MACHINE_ARM64: u16 = 0xAA64;

				#[link(name = "kernel32")]
				unsafe extern "system" {
					fn GetCurrentProcess() -> *mut core::ffi::c_void;

					fn IsWow64Process2(
						hProcess: *mut core::ffi::c_void,

						pProcessMachine: *mut u16,

						pNativeMachine: *mut u16,
					) -> i32;
				}

				let mut ProcessMachine: u16 = 0;

				let mut NativeMachine: u16 = 0;

				let Succeeded = unsafe {
					IsWow64Process2(
						GetCurrentProcess(),
						&mut ProcessMachine,
						&mut NativeMachine,
					)
				};

				Succeeded != 0
					&& NativeMachine == IMAGE_FILE_MACHINE_ARM64
					&& ProcessMachine != 0
			}))
		))
	}

	#[cfg(not(any(target_os = "macos", target_os = "windows")))]
	{
		Ok(json!(false))
	}
}

use serde_json::{Value, json};
