//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::Probes::SystemIdleSeconds: OS idle seconds probe

/// OS idle time in seconds since the last user input event.
#[cfg(target_os = "windows")]
pub(crate) fn Fn() -> u64 {
	#[repr(C)]
	struct LastInputInfo {
		Size: u32,

		TickCount: u32,
	}

	#[link(name = "user32")]
	unsafe extern "system" {
		fn GetLastInputInfo(Info: *mut LastInputInfo) -> i32;
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetTickCount() -> u32;
	}

	let mut Info = LastInputInfo {
		Size: std::mem::size_of::<LastInputInfo>() as u32,

		TickCount: 0,
	};

	// SAFETY: `Info` is a valid, correctly sized `LASTINPUTINFO`; the call
	// only writes the last-input tick count into it.
	if unsafe { GetLastInputInfo(&mut Info) } == 0 {
		return 0;
	}

	// SAFETY: `GetTickCount` has no preconditions and only reads the clock.
	let Now = unsafe { GetTickCount() };

	Now.wrapping_sub(Info.TickCount) as u64 / 1000
}

/// Non-Windows fallback: no idle probe, report zero idle seconds.
#[cfg(not(target_os = "windows"))]
pub(crate) fn Fn() -> u64 { 0 }
