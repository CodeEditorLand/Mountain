//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime: system idle time
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on macOS returns the idle time in
//!   milliseconds - the minimum of the key-down and left-mouse-down intervals,
//!   truncated to `u64`; on Windows returns the system-wide idle time in
//!   milliseconds from `GetLastInputInfo` (`GetTickCount - dwTime`, wrapping);
//!   on Linux returns the X11 idle time in milliseconds from `xprintidle` or
//!   `XScreenSaverQueryInfo` (libX11/libXss loaded at runtime); other hosts
//!   return `0`.
//! - `MUST` use the minimum of the key-down and left-mouse-down idle intervals
//!   on macOS (mechanism: `Key.min(Mouse)`).
//! - `MUST` return `0` when `GetLastInputInfo` fails (mechanism: `Ok == 0`
//!   early return) and on hosts other than macOS, Windows and Linux.
//!
//! ## Limits
//!
//! - Queries only key-down and left-mouse-down on macOS; right mouse, scroll
//!   and other input do not reset the interval.
//! - Truncates fractional milliseconds.
//! - On Windows the interval covers every input device (keyboard, mouse, touch,
//!   pen) reported by the desktop session, not just key/left-mouse.
//! - On Linux a Wayland session without XWayland, or an X server without the
//!   XScreenSaver extension, has no readable idle timer: `Fn` answers `0` and
//!   `GetSystemIdleState` answers `"unknown"` for that case.
//! - Always `Ok`, never `Err`.

/// Returns the platform idle time in milliseconds, or `0` where unsupported.
pub fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		unsafe extern "C" {
			fn CGEventSourceSecondsSinceLastEventType(
				eventSourceState: i32,

				eventType: u32,
			) -> c_double;
		}

		const kCGEventSourceStateHIDSystemState: i32 = 1;

		let Idle = unsafe {
			let Key = CGEventSourceSecondsSinceLastEventType(
				kCGEventSourceStateHIDSystemState,
				{
					let Eliminated: u32 = 10;

					Eliminated
				},
			);

			Key.min(CGEventSourceSecondsSinceLastEventType(
				kCGEventSourceStateHIDSystemState,
				{
					let Eliminated: u32 = 1;

					Eliminated
				},
			))
		};

		use std::ffi::c_double;

		Ok(json!((Idle * 1000.0) as u64))
	}

	#[cfg(target_os = "windows")]
	{
		#[repr(C)]
		struct LastInputInfo {
			cb_size: u32,

			dw_time: u32,
		}

		#[link(name = "user32")]
		unsafe extern "system" {
			fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
		}

		#[link(name = "kernel32")]
		unsafe extern "system" {
			fn GetTickCount() -> u32;
		}

		let mut Info = LastInputInfo {
			cb_size: std::mem::size_of::<LastInputInfo>() as u32,

			dw_time: 0,
		};

		let Succeeded = unsafe { GetLastInputInfo(&mut Info) };

		if Succeeded == 0 {
			return Ok(json!(0));
		}

		let Idle = unsafe { GetTickCount().wrapping_sub(Info.dw_time) };

		Ok(json!(Idle as u64))
	}

	#[cfg(target_os = "linux")]
	{
		Ok(json!(Linux_Idle_Ms().unwrap_or(0)))
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "windows",
		target_os = "linux"
	)))]
	{
		Ok(json!(0))
	}
}

/// Returns the X11 idle time in milliseconds, or `None` when no idle timer can
/// be read.
///
/// Tries `xprintidle` first, then dynamically loads `libX11.so.6` and
/// `libXss.so.1` to call `XScreenSaverQueryInfo`.
#[cfg(any(target_os = "linux", test))]
pub(super) fn Linux_Idle_Ms() -> Option<u64> {
	#[cfg(target_os = "linux")]
	{
		if let Ok(Output) = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("xprintidle"),
			&Hosted::Process::Cancellation::New(),
		) {
			if Output.Success {
				if let Ok(Idle) = Output.Stdout.Text().trim().parse::<u64>() {
					return Some(Idle);
				}
			}
		}

		X11::Idle_Ms()
	}

	#[cfg(not(target_os = "linux"))]
	{
		None
	}
}

#[cfg(target_os = "linux")]
mod X11 {
	use std::ffi::{c_char, c_int, c_ulong, c_void};

	/// `XScreenSaverInfo` from `<X11/extensions/scrnsaver.h>`.
	#[repr(C)]
	pub(super) struct ScreenSaverInfo {
		pub window: c_ulong,

		pub state: c_int,

		pub kind: c_int,

		pub til_or_since: c_ulong,

		pub idle: c_ulong,

		pub event_mask: c_ulong,
	}

	type OpenDisplayFunction =
		unsafe extern "C" fn(*const c_char) -> *mut c_void;

	type DefaultRootWindowFunction =
		unsafe extern "C" fn(*mut c_void) -> c_ulong;

	type AllocInfoFunction = unsafe extern "C" fn() -> *mut ScreenSaverInfo;

	type QueryInfoFunction = unsafe extern "C" fn(
		*mut c_void,
		c_ulong,
		*mut ScreenSaverInfo,
	) -> c_int;

	type CloseDisplayFunction = unsafe extern "C" fn(*mut c_void) -> c_int;

	type FreeFunction = unsafe extern "C" fn(*mut c_void);

	#[link(name = "dl")]
	unsafe extern "C" {
		fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;

		fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;

		fn dlclose(handle: *mut c_void) -> c_int;
	}

	pub(super) fn Idle_Ms() -> Option<u64> {
		const RTLD_LAZY: c_int = 1;

		unsafe {
			let X11 = dlopen(c"libX11.so.6".as_ptr(), RTLD_LAZY);

			if X11.is_null() {
				return None;
			}

			let Xss = dlopen(c"libXss.so.1".as_ptr(), RTLD_LAZY);

			if Xss.is_null() {
				dlclose(X11);

				return None;
			}

			let Outcome = Probe(X11, Xss);

			dlclose(Xss);

			dlclose(X11);

			Outcome
		}
	}

	/// Queries one `XScreenSaverInfo` and releases every handle it obtained.
	///
	/// # Safety
	///
	/// `X11` and `Xss` must be live handles returned by `dlopen`.
	unsafe fn Probe(X11: *mut c_void, Xss: *mut c_void) -> Option<u64> {
		unsafe {
			let Open: Option<OpenDisplayFunction> =
				std::mem::transmute(dlsym(X11, c"XOpenDisplay".as_ptr()));

			let Root: Option<DefaultRootWindowFunction> =
				std::mem::transmute(dlsym(X11, c"XDefaultRootWindow".as_ptr()));

			let Alloc: Option<AllocInfoFunction> = std::mem::transmute(dlsym(
				Xss,
				c"XScreenSaverAllocInfo".as_ptr(),
			));

			let Query: Option<QueryInfoFunction> = std::mem::transmute(dlsym(
				Xss,
				c"XScreenSaverQueryInfo".as_ptr(),
			));

			let Close: Option<CloseDisplayFunction> =
				std::mem::transmute(dlsym(X11, c"XCloseDisplay".as_ptr()));

			let (
				Some(Open),
				Some(Root),
				Some(Alloc),
				Some(Query),
				Some(Close),
				Some(Free),
			) = (Open, Root, Alloc, Query, Close, {
				let Eliminated: Option<FreeFunction> =
					std::mem::transmute(dlsym(X11, c"XFree".as_ptr()));
				Eliminated
			})
			else {
				return None;
			};

			let Display = Open(std::ptr::null());

			if Display.is_null() {
				return None;
			}

			let Info = Alloc();

			if Info.is_null() {
				Close(Display);

				return None;
			}

			let Idle = if Query(Display, Root(Display), Info) != 0 {
				Some((*Info).idle as u64)
			} else {
				None
			};

			Free(Info as *mut c_void);

			Close(Display);

			Idle
		}
	}
}

use serde_json::{Value, json};
