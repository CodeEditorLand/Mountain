//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::Probes::IsScreenLocked: screen-lock probe

/// Whether the interactive desktop is locked.
///
/// On Windows the input desktop belongs to Winlogon while the lock screen is
/// up, so `OpenInputDesktop` with `DESKTOP_SWITCHDESKTOP` answers null. Every
/// other platform has no probe here and reports unlocked.
#[cfg(target_os = "windows")]
pub(crate) fn Fn() -> bool {
	#[link(name = "user32")]
	unsafe extern "system" {
		fn OpenInputDesktop(
			Flags: u32,

			Inherit: i32,

			DesiredAccess: u32,
		) -> *mut std::ffi::c_void;

		fn CloseDesktop(Desktop: *mut std::ffi::c_void) -> i32;
	}

	/// `DESKTOP_SWITCHDESKTOP`: access right needed to switch the desktop.
	const DESKTOP_SWITCHDESKTOP: u32 = 0x0100;

	// SAFETY: `OpenInputDesktop` takes plain flags and returns an owned
	// desktop handle (or null); the handle is closed exactly once below.
	let Desktop = unsafe { OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP) };

	if Desktop.is_null() {
		return true;
	}

	// SAFETY: `Desktop` is the live handle returned above.
	unsafe { CloseDesktop(Desktop) };

	false
}

/// Non-Windows fallback: no lock-screen probe, report unlocked.
#[cfg(not(target_os = "windows"))]
pub(crate) fn Fn() -> bool { false }
