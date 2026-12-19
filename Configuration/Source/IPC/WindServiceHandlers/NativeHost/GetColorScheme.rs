//! # Mountain::IPC::WindServiceHandlers::NativeHost::GetColorScheme: OS colour scheme probe
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns `{ "dark": <bool>,
//!   "highContrast": <bool> }`.
//! - `MUST` compute `dark` once via `DetectDarkMode` and cache it in
//!   `DarkModeCache` for the process lifetime; `MUST NOT` re-query `dark` on
//!   later calls.
//! - `MUST` probe `highContrast` on every call: Windows registry
//!   `HighContrast\Flags` or GNOME `org.gnome.desktop.a11y.interface
//!   high-contrast`.
//! - Refuses a failed or unsupported probe when ... returns `false` for that
//!   flag (mechanism: `.ok().map(...).unwrap_or(false)` and `#[cfg]` arms).
//!
//! ## Limits
//!
//! - A dark/light switch after the first call is not observed until restart.
//! - `highContrast` is always `false` on macOS (only Windows and Linux probe
//!   it).
//! - Always `Ok`, never `Err`.
//!
//! Implementation detail: `DarkModeCache` and `DetectDarkMode` are private
//! state and helper used only by `Fn`.

use std::sync::OnceLock;

use serde_json::{Value, json};

/// Cached dark-mode answer for the process lifetime; initialised on first use.
///
/// Detection spawns `defaults`, `reg`, `gsettings` or `xfconf-query`, so the
/// answer is computed once and later calls read the cache.
static DarkModeCache:OnceLock<bool> = OnceLock::new();

/// Returns the cached dark-mode flag and the current high-contrast flag.
pub async fn Fn() -> Result<Value, String> {
	let Dark = *DarkModeCache.get_or_init(DetectDarkMode);

	let HighContrast = {
		#[cfg(target_os = "windows")]
		{
			std::process::Command::new("reg")
				.args([
					"query",
					"HKCU\\Control Panel\\Accessibility\\HighContrast",
					"/v",
					"Flags",
				])
				.output()
				.ok()
				.map(|O| {
					let Output = String::from_utf8_lossy(&O.stdout);

					Output.contains("0x1") || Output.contains("REG_DWORD    1")
				})
				.unwrap_or(false)
		}

		#[cfg(not(target_os = "windows"))]
		{
			#[cfg(target_os = "linux")]
			{
				std::process::Command::new("gsettings")
					.args([
						"get",
						"org.gnome.desktop.a11y.interface",
						"high-contrast",
					])
					.output()
					.ok()
					.map(|O| {
						String::from_utf8_lossy(&O.stdout).trim() == "true"
					})
					.unwrap_or(false)
			}

			#[cfg(not(target_os = "linux"))]
			{
				false
			}
		}
	};

	Ok(json!({ "dark": Dark, "highContrast": HighContrast }))
}

/// Detects the platform dark-mode preference; runs once per process.
fn DetectDarkMode() -> bool {
	// runs once then cached via OnceLock
	#[cfg(target_os = "macos")]
	{
		std::process::Command::new("defaults")
			.args(["read", "-g", "AppleInterfaceStyle"])
			.output()
			.ok()
			.map(|O| {
				String::from_utf8_lossy(&O.stdout)
					.trim()
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false)
	}

	#[cfg(target_os = "windows")]
	{
		std::process::Command::new("reg")
			.args([
				"query",
				"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\\
				 Personalize",
				"/v",
				"AppsUseLightTheme",
			])
			.output()
			.ok()
			.map(|O| {
				let Output = String::from_utf8_lossy(&O.stdout);

				Output.contains("0x0") || Output.contains("REG_DWORD    0")
			})
			.unwrap_or(false)
	}

	#[cfg(target_os = "linux")]
	{
		let GtkDark = std::process::Command::new("gsettings")
			.args(["get", "org.gnome.desktop.interface", "color-scheme"])
			.output()
			.ok()
			.map(|O| String::from_utf8_lossy(&O.stdout).contains("dark"))
			.unwrap_or(false);

		if GtkDark {
			return true;
		}

		let GtkTheme = std::process::Command::new("gsettings")
			.args(["get", "org.gnome.desktop.interface", "gtk-theme"])
			.output()
			.ok()
			.map(|O| {
				String::from_utf8_lossy(&O.stdout)
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false);

		if GtkTheme {
			return true;
		}

		let KdeDark = std::env::var("KDE_COLOR_SCHEME")
			.ok()
			.map(|V| V.to_lowercase().contains("dark"))
			.unwrap_or(false);

		if KdeDark {
			return true;
		}

		let XfceDark = std::process::Command::new("xfconf-query")
			.args(["-c", "xsettings", "-p", "/Net/ThemeName"])
			.output()
			.ok()
			.map(|O| {
				String::from_utf8_lossy(&O.stdout)
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false);

		XfceDark
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "windows",
		target_os = "linux"
	)))]
	{
		false
	}
}
