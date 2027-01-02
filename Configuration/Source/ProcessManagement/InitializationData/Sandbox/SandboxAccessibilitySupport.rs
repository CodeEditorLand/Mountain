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
//! - macOS reads the `com.apple.universalaccess` `voiceOverOnOffKey` preference
//!   through CoreFoundation, the value
//!   `NSWorkspace.sharedWorkspace.voiceOverEnabled` mirrors and Chromium
//!   observes for VoiceOver screen-reader detection.
//! - Linux mirrors Chromium's `AtkUtilAuraLinux::ShouldEnableAccessibility`:
//!   `ACCESSIBILITY_ENABLED` / `GNOME_ACCESSIBILITY` / `QT_ACCESSIBILITY` exact
//!   `"1"` (enable) or `"0"` (disable) wins first; then the session
//!   `org.a11y.Bus` `org.a11y.Status.IsEnabled` property through `gdbus`; then
//!   `gsettings get org.gnome.desktop.interface toolkit-accessibility`. Each
//!   external command is bounded by a 500 ms timeout and a missing tool or
//!   failed query falls through to the next signal; no signal reports false.
//! - Other systems report false; the upstream workbench still honours
//!   `editor.accessibilitySupport: on` there.
//!
//! ## Limits
//!
//! - Probed once per payload construction; there is no listener for a screen
//!   reader starting or stopping mid-session.
//! - The override is trimmed and matched case-insensitively; any other value
//!   falls through to the OS probe. The Linux environment variables are matched
//!   exactly like Chromium (`"1"`/`"0"`, no trimming).
//! - The Linux D-Bus and GSettings signals require `gdbus` and `gsettings` on
//!   `PATH`; when both are unavailable the probe reports false unless an
//!   environment variable or `LAND_ACCESSIBILITY_SUPPORT` decides.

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
pub(crate) fn Override(Value: &str) -> Option<bool> {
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
		let mut Enabled: i32 = 0;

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

	#[cfg(target_os = "macos")]
	{
		ProbeMacVoiceOver()
	}

	#[cfg(target_os = "linux")]
	{
		ProbeLinux()
	}

	#[cfg(not(any(
		target_os = "windows",
		target_os = "macos",
		target_os = "linux"
	)))]
	{
		false
	}
}

/// Reads `com.apple.universalaccess voiceOverOnOffKey` through CoreFoundation,
/// the preference backing `NSWorkspace.sharedWorkspace.voiceOverEnabled`.
#[cfg(target_os = "macos")]
fn ProbeMacVoiceOver() -> bool {
	use std::ffi::{c_char, c_void};

	#[link(name = "CoreFoundation", kind = "framework")]
	unsafe extern "C" {
		fn CFStringCreateWithCString(
			Allocator: *const c_void,
			Text: *const c_char,
			Encoding: u32,
		) -> *const c_void;

		fn CFPreferencesCopyAppValue(
			Key: *const c_void,
			Application: *const c_void,
		) -> *const c_void;

		fn CFGetTypeID(Value: *const c_void) -> usize;

		fn CFBooleanGetTypeID() -> usize;

		fn CFBooleanGetValue(Value: *const c_void) -> u8;

		fn CFRelease(Value: *const c_void);
	}

	/// `kCFStringEncodingUTF8` from CoreFoundation's `CFStringEncoding`.
	const UTF8_ENCODING: u32 = 0x0800_0100;

	// SAFETY: every CoreFoundation call receives live pointers created in this
	// block; null results are checked before use and every non-null created or
	// copied reference is released exactly once.
	unsafe {
		let Key = CFStringCreateWithCString(
			core::ptr::null(),
			c"voiceOverOnOffKey".as_ptr(),
			UTF8_ENCODING,
		);

		let Domain = CFStringCreateWithCString(
			core::ptr::null(),
			c"com.apple.universalaccess".as_ptr(),
			UTF8_ENCODING,
		);

		if Key.is_null() || Domain.is_null() {
			if !Key.is_null() {
				CFRelease(Key);
			}

			if !Domain.is_null() {
				CFRelease(Domain);
			}

			return false;
		}

		let Value = CFPreferencesCopyAppValue(Key, Domain);

		let Enabled = !Value.is_null()
			&& CFGetTypeID(Value) == CFBooleanGetTypeID()
			&& CFBooleanGetValue(Value) != 0;

		if !Value.is_null() {
			CFRelease(Value);
		}

		CFRelease(Key);

		CFRelease(Domain);

		Enabled
	}
}

/// Chromium's Linux accessibility enable variables, in precedence order.
#[cfg(target_os = "linux")]
const LINUX_ACCESSIBILITY_ENVIRONMENT: [&str; 3] =
	["ACCESSIBILITY_ENABLED", "GNOME_ACCESSIBILITY", "QT_ACCESSIBILITY"];

/// Chromium's exact `"1"`/`"0"` environment override, or `None` for any other
/// value.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn EnvironmentOverride(Value: &str) -> Option<bool> {
	match Value {
		"1" => Some(true),

		"0" => Some(false),

		_ => None,
	}
}

/// Parses the `org.a11y.Status.IsEnabled` GVariant boolean (`(<true>,)`).
#[cfg(any(target_os = "linux", test))]
pub(crate) fn ParseDBusBoolean(Text: &str) -> Option<bool> {
	for Token in
		Text.split(|Character: char| !Character.is_ascii_alphanumeric())
	{
		if Token.eq_ignore_ascii_case("true") {
			return Some(true);
		}

		if Token.eq_ignore_ascii_case("false") {
			return Some(false);
		}
	}

	None
}

/// Parses `gsettings get org.gnome.desktop.interface toolkit-accessibility`.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn ParseGSettingsBoolean(Text: &str) -> Option<bool> {
	match Text.trim().to_ascii_lowercase().as_str() {
		"true" => Some(true),

		"false" => Some(false),

		_ => None,
	}
}

/// Linux probe mirroring Chromium's
/// `AtkUtilAuraLinux::ShouldEnableAccessibility`.
#[cfg(target_os = "linux")]
fn ProbeLinux() -> bool {
	for Name in LINUX_ACCESSIBILITY_ENVIRONMENT {
		if let Some(Value) = Hosted::Environment::Read::String(Name) {
			if let Some(Enabled) = EnvironmentOverride(&Value) {
				return Enabled;
			}
		}
	}

	if let Some(Enabled) = RunLinuxProbe(
		"gdbus",
		&[
			"call",
			"--session",
			"--dest",
			"org.a11y.Bus",
			"--object-path",
			"/org/a11y/bus",
			"--method",
			"org.freedesktop.DBus.Properties.Get",
			"org.a11y.Status",
			"IsEnabled",
		],
		ParseDBusBoolean,
	) {
		return Enabled;
	}

	RunLinuxProbe(
		"gsettings",
		&["get", "org.gnome.desktop.interface", "toolkit-accessibility"],
		ParseGSettingsBoolean,
	)
	.unwrap_or(false)
}

/// Runs one bounded Linux probe command and parses its stdout.
#[cfg(target_os = "linux")]
fn RunLinuxProbe<F>(
	Program: &str,

	Arguments: &[&str],

	Parse: F,
) -> Option<bool>
where
	F: FnOnce(&str) -> Option<bool>, {
	let Outcome = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::Specification::New(Program)
			.With_Arguments(Arguments.iter().copied())
			.With_Timeout(std::time::Duration::from_millis(500)),
		&Hosted::Process::Cancellation::New(),
	)
	.ok()?;

	if !Outcome.Success {
		return None;
	}

	Parse(&Outcome.Stdout.Text())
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

	#[test]
	fn EnvironmentOverride_Matches_Chromium_Exact_Values() {
		assert_eq!(super::EnvironmentOverride("1"), Some(true));

		assert_eq!(super::EnvironmentOverride("0"), Some(false));

		for Other in ["", "true", " 1 ", "2", "yes"] {
			assert_eq!(super::EnvironmentOverride(Other), None, "{Other}");
		}
	}

	#[test]
	fn ParseDBusBoolean_Reads_GVariant_Boolean() {
		assert_eq!(super::ParseDBusBoolean("(<true>,)\n"), Some(true));

		assert_eq!(super::ParseDBusBoolean("(<false>,)\n"), Some(false));

		assert_eq!(super::ParseDBusBoolean("()"), None);
	}

	#[test]
	fn ParseGSettingsBoolean_Reads_GSettings_Output() {
		assert_eq!(super::ParseGSettingsBoolean("true\n"), Some(true));

		assert_eq!(super::ParseGSettingsBoolean("false\n"), Some(false));

		assert_eq!(super::ParseGSettingsBoolean("error\n"), None);
	}
}
