//! # LibraryMountain::Binary::Host::DeepLink::Register: opt-in OS protocol registration
//!
//! ## Contract
//!
//! - `Fn()`: reads `RegisterProtocol` through `LandFixTier::Resolve` (`1`,
//!   `true`, `on`, `enabled`, `yes` enable it; anything else is a no-op). When
//!   enabled on Windows it writes `HKCU\Software\Classes\<scheme>` and
//!   `...\shell\open\command` for `land` and the resolved `ProductURLProtocol`
//!   (`fiddee`) through `reg.exe add`, pointing the open command at the current
//!   executable with `"%1"`.
//! - `MUST` run only at runtime and only when explicitly enabled: no build
//!   step, no new crate and no registry write happens by default.
//! - On Linux it writes `$XDG_DATA_HOME/applications/land-url-handler.desktop`
//!   and runs `xdg-mime default` for each scheme (`RegisterLinux`). On macOS
//!   runtime registration is a no-op: the schemes are declared statically in
//!   the app bundle's `Info.plist` as `CFBundleURLTypes`; the pure
//!   fragment/merge builder for those schemes lives in
//!   `Binary::Build::Support::BundleInfoPlist` (`Url_Types`, `Merge_Into`,
//!   `Configured`).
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

/// Write the per-user XDG desktop entry and `xdg-mime default` handlers.
#[cfg(any(target_os = "linux", test))]
pub mod RegisterLinux;

/// Registers the OS URI schemes when `RegisterProtocol` is explicitly enabled.
pub fn Fn() {
	if !matches!(
		crate::LandFixTier::Resolve("RegisterProtocol")
			.unwrap_or_default()
			.trim()
			.to_ascii_lowercase()
			.as_str(),
		"1" | "true" | "on" | "enabled" | "yes"
	) {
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

	#[cfg(target_os = "linux")]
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

		match RegisterLinux::Fn(&Schemes, &Exe) {
			Ok(()) => {
				dev_log!(
					"lifecycle",
					"[DeepLink] [RegisterProtocol] Registered {}:// -> {}",
					Schemes.join("://, "),
					Exe.display()
				);
			},

			Err(Error) => {
				dev_log!(
					"lifecycle",
					"warn: [DeepLink] [RegisterProtocol] Failed to register \
					 {}://: {}",
					Schemes.join("://, "),
					Error
				);
			},
		}
	}

	#[cfg(not(any(target_os = "windows", target_os = "linux")))]
	{
		let _ = &Schemes;

		dev_log!(
			"lifecycle",
			"warn: [DeepLink] [RegisterProtocol] runtime OS protocol \
			 registration is not performed on this platform; macOS declares \
			 the schemes ({}) through CFBundleURLTypes in the app bundle \
			 Info.plist (Binary::Build::Support::BundleInfoPlist)",
			Schemes.join(", ")
		);
	}
}

use crate::dev_log;
