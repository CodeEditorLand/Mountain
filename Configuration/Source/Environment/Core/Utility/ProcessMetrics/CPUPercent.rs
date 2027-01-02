//! # LibraryMountain::Environment::Core::Utility::ProcessMetrics::CPUPercent: average CPU share of the current process as a percentage since it started

/// Average CPU share of the current process as a percentage since it started
/// (`ps -o %cpu=` on macOS, `/proc/self/stat` ticks over `/proc/uptime` on
/// Linux, `GetProcessTimes` over `GetSystemTimeAsFileTime` on Windows; `0.0`
/// elsewhere or on a failed probe).
pub fn Fn() -> f64 {
	#[cfg(target_os = "macos")]
	{
		let Ok(Output) = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("ps").With_Arguments([
				String::from("-o"),
				String::from("%cpu="),
				String::from("-p"),
				std::process::id().to_string(),
			]),
			&Hosted::Process::Cancellation::New(),
		) else {
			return 0.0;
		};

		return Output
			.Stdout
			.Text()
			.split_whitespace()
			.next()
			.and_then(|Value| Value.parse::<f64>().ok())
			.unwrap_or(0.0);
	}

	#[cfg(target_os = "linux")]
	{
		let Stat = match std::fs::read_to_string("/proc/self/stat") {
			Ok(Content) => Content,

			Err(_) => {
				return 0.0;
			},
		};

		let Uptime = match std::fs::read_to_string("/proc/uptime") {
			Ok(Content) => {
				Content
					.split_whitespace()
					.next()
					.and_then(|Value| Value.parse::<f64>().ok())
					.unwrap_or(0.0)
			},

			Err(_) => {
				return 0.0;
			},
		};

		// Everything after the comm field's closing parenthesis is field 3
		// onward: index 11 is utime, 12 stime, 19 starttime (clock ticks).
		let AfterComm = match Stat.rsplit_once(')') {
			Some((_, Tail)) => Tail,

			None => {
				return 0.0;
			},
		};

		let Fields: Vec<&str> = AfterComm.split_whitespace().collect();

		let TicksPerSecond = 100.0;

		let UserTicks = Fields
			.get(11)
			.and_then(|Value| Value.parse::<f64>().ok())
			.unwrap_or(0.0);

		let SystemTicks = Fields
			.get(12)
			.and_then(|Value| Value.parse::<f64>().ok())
			.unwrap_or(0.0);

		let ElapsedSeconds = Uptime
			- Fields
				.get(19)
				.and_then(|Value| Value.parse::<f64>().ok())
				.unwrap_or(0.0)
				/ TicksPerSecond;

		if ElapsedSeconds <= 0.0 {
			return 0.0;
		}

		return ((UserTicks + SystemTicks) / TicksPerSecond) / ElapsedSeconds
			* 100.0;
	}

	#[cfg(target_os = "windows")]
	{
		#[repr(C)]
		struct FileTime {
			LowDateTime: u32,

			HighDateTime: u32,
		}

		impl FileTime {
			fn ToU64(&self) -> u64 {
				((self.HighDateTime as u64) << 32) | self.LowDateTime as u64
			}
		}

		#[link(name = "kernel32")]
		unsafe extern "system" {
			fn GetCurrentProcess() -> *mut std::ffi::c_void;

			fn GetProcessTimes(
				hProcess: *mut std::ffi::c_void,

				lpCreationTime: *mut FileTime,

				lpExitTime: *mut FileTime,

				lpKernelTime: *mut FileTime,

				lpUserTime: *mut FileTime,
			) -> i32;

			fn GetSystemTimeAsFileTime(lpSystemTimeAsFileTime: *mut FileTime);
		}

		let mut Creation = FileTime { HighDateTime: 0, LowDateTime: 0 };

		let mut Exit = FileTime { HighDateTime: 0, LowDateTime: 0 };

		let mut Kernel = FileTime { HighDateTime: 0, LowDateTime: 0 };

		let mut User = FileTime { HighDateTime: 0, LowDateTime: 0 };

		let mut Now = FileTime { HighDateTime: 0, LowDateTime: 0 };

		// SAFETY: plain Win32 queries on the current-process pseudo-handle
		// with stack-owned output buffers; the return value is checked.
		let Succeeded = unsafe {
			GetProcessTimes(
				GetCurrentProcess(),
				&mut Creation,
				&mut Exit,
				&mut Kernel,
				&mut User,
			)
		};

		if Succeeded == 0 {
			return 0.0;
		}

		// SAFETY: writes one FILETIME into the stack-owned `Now` buffer.
		unsafe { GetSystemTimeAsFileTime(&mut Now) };

		let Elapsed = Now.ToU64().saturating_sub(Creation.ToU64());

		let CPU = Kernel.ToU64().saturating_add(User.ToU64());

		if Elapsed == 0 {
			return 0.0;
		}

		return CPU as f64 / Elapsed as f64 * 100.0;
	}

	#[allow(unreachable_code)]
	0.0
}

#[cfg(all(test, target_os = "windows"))]
mod Tests {
	use super::Fn as CPUPercent;

	#[test]
	fn ReportsFiniteNonNegativeAverage() {
		let Value = CPUPercent();

		assert!(Value.is_finite(), "{Value}");

		assert!(Value >= 0.0, "{Value}");
	}
}
