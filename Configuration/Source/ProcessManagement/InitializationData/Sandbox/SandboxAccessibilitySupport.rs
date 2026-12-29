//! # LibraryMountain::ProcessManagement::InitializationData::Sandbox::SandboxAccessibilitySupport: screen-reader signal
//!
//! ## Contract
//!
//! - `Fn() -> bool`: whether the `ISandboxConfiguration` payload advertises
//!   `accessibilitySupport: true`, the same signal Electron's
//!   `app.accessibilitySupportEnabled` gives the upstream workbench.
//! - `LAND_ACCESSIBILITY_SUPPORT` overrides the probe: `1|true|on|yes|enabled`
//!   is true, `0|false|off|no|disabled` is false, unset or `auto` probes the OS
//!   (mechanism: `Override` then `Probe`).
//! - Windows probes `SystemParametersInfoW(SPI_GETSCREENREADER)`, the call
//!   Electron makes for `app.accessibilitySupportEnabled`.
//! - Other systems report false; the upstream workbench still honours
//!   `editor.accessibilitySupport: on` there.
//!
//! ## Limits
//!
//! - Probed once per payload construction; there is no listener for a screen
//!   reader starting or stopping mid-session.
//! - The override is trimmed and matched case-insensitively; any other value
//!   falls through to the OS probe.

/// Whether the sandbox payload advertises screen-reader accessibility support.
pub fn Fn() -> bool {
	if let Some(Value) =
		Hosted::Environment::Read::String("LAND_ACCESSIBILITY_SUPPORT")
	{
		if let Some(Enabled) = Override(&Value) {
			return Enabled;
		}
	}

	Probe()
}

/// The explicit environment override, or `None` when the probe decides.
pub(crate) fn Override(Value:&str) -> Option<bool> {
	match Value.trim().to_ascii_lowercase().as_str() {
		"1" | "true" | "on" | "yes" | "enabled" => Some(true),

		"0" | "false" | "off" | "no" | "disabled" => Some(false),

		_ => None,
	}
}

/// The OS screen-reader probe (Electron's `app.accessibilitySupportEnabled`).
fn Probe() -> bool {
	#[cfg(target_os = "windows")]
	{
		let mut Enabled:i32 = 0;

		// SAFETY: `SystemParametersInfoW` with `SPI_GETSCREENREADER` writes one
		// `BOOL` into the pointed-to value; `Enabled` is a live stack `i32`.
		let Succeeded = unsafe {
			windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
				windows_sys::Win32::UI::WindowsAndMessaging::SPI_GETSCREENREADER,

				0,

				(&mut Enabled as *mut i32) as *mut core::ffi::c_void,

				0,
			)
		};

		Succeeded != 0 && Enabled != 0
	}

	#[cfg(not(target_os = "windows"))]
	{
		false
	}
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Override_Recognises_Truthy_Falsy_And_Auto() {
		for Truthy in ["1", "true", "ON", " yes ", "enabled"] {
			assert_eq!(super::Override(Truthy), Some(true), "{Truthy}");
		}

		for Falsy in ["0", "false", "off", "NO", " disabled "] {
			assert_eq!(super::Override(Falsy), Some(false), "{Falsy}");
		}

		for Auto in ["", "auto", "maybe"] {
			assert_eq!(super::Override(Auto), None, "{Auto}");
		}
	}
}
