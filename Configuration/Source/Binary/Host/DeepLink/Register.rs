//! # LibraryMountain::Binary::Host::DeepLink::Register: opt-in OS protocol registration
//!
//! ## Contract
//!
//! - `Fn()`: reads `RegisterProtocol` through `LandFixTier::Resolve`
//!   (`1`, `true`, `on`, `enabled`, `yes` enable it; anything else is a no-op).
//!   When enabled on Windows it writes `HKCU\Software\Classes\<scheme>` and
//!   `...\shell\open\command` for `land` and the resolved `ProductUrlProtocol`
//!   (`fiddee`) through `reg.exe add`, pointing the open command at the current
//!   executable with `"%1"`.
//! - `MUST` run only at runtime and only when explicitly enabled: no build
//!   step, no new crate and no registry write happens by default.
//! - On non-Windows platforms the function logs that registration is not
//!   implemented and returns; macOS `CFBundleURLTypes` and Linux `.desktop`
//!   MIME registration need bundler support and are reported, not attempted.
//!
//! ## Limits
//!
//! - Uses the `reg.exe` child process rather than the `winreg` crate: `winreg`
//!   is only a transitive lockfile entry, not a Mountain dependency, and adding
//!   it would change the lockfile.
//! - Writes per-user (`HKCU`) only; no elevation, no unregister helper and no
//!   verification read-back.
//! - Does not register `vscode://` (that would hijack an installed VS Code);
//!   only `land://` and the product protocol are registered.
//! - Registration is best-effort: a `reg.exe` failure is logged and startup
//!   continues.
//!
//! Schema index: this file holds the `Fn` entry point and declares its helper
//! children.

/// Resolve the schemes to register: `land` plus the product URL protocol.
pub mod Schemes;

/// Whether a value is a valid URI scheme name.
pub mod IsScheme;

/// Write the per-user registry keys for one scheme (Windows only).
#[cfg(target_os = "windows")]
pub mod RegisterWindows;

/// Run one `reg.exe add` invocation (Windows only).
#[cfg(target_os = "windows")]
pub mod RunReg;

/// Registers the OS URI schemes when `RegisterProtocol` is explicitly enabled.
pub fn Fn() {
	let Setting =
		crate::LandFixTier::Resolve("RegisterProtocol").unwrap_or_default();

	let Enabled = matches!(
		Setting.trim().to_ascii_lowercase().as_str(),
		"1" | "true" | "on" | "enabled" | "yes"
	);

	if !Enabled {
		return;
	}

	let Schemes = Schemes::Fn();

	#[cfg(target_os = "windows")]
	{
		let Exe = match std::env::current_exe() {
			Ok(Exe) => Exe,

			Err(Error) => {
				dev_log!(
					"lifecycle",
					"warn: [DeepLink] [RegisterProtocol] current_exe \
					 unavailable: {}",
					Error
				);

				return;
			},
		};

		for Scheme in &Schemes {
			match RegisterWindows::Fn(Scheme, &Exe) {
				Ok(()) => {
					dev_log!(
						"lifecycle",
						"[DeepLink] [RegisterProtocol] Registered {}:// -> {}",
						Scheme,
						Exe.display()
					);
				},

				Err(Error) => {
					dev_log!(
						"lifecycle",
						"warn: [DeepLink] [RegisterProtocol] Failed to register \
						 {}://: {}",
						Scheme,
						Error
					);
				},
			}
		}
	}

	#[cfg(not(target_os = "windows"))]
	{
		let _ = &Schemes;

		dev_log!(
			"lifecycle",
			"warn: [DeepLink] [RegisterProtocol] OS protocol registration is \
			 not implemented on this platform (schemes: {})",
			Schemes.join(", ")
		);
	}
}

use crate::dev_log;
