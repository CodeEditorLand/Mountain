//! # Mountain::Environment::Utility::ProcessMetrics
//!
//! ## What this is
//!
//! Real process-level sampling for the health and status reporters:
//! `Memory` returns `(private, shared, resident)` bytes for the running
//! Mountain process (`ps` on macOS, `tasklist` on Windows, `/proc/self/statm`
//! on Linux); `ResidentMegabytes` and `CpuPercent` are the scalar forms the
//! status reporter's performance and service-discovery metrics carry.
//!
//! ## Why it exists
//!
//! `process_get_memory_info` owned its own platform probe while the status
//! reporter carried placeholder constants (`Memory() -> 50.0`,
//! `Processor() -> 15.0`); one probe now feeds both with measured values.
//!
//! ## What it refuses
//!
//! - A failed probe or an unsupported platform: `Memory` returns `None`, the
//!   scalars return `0.0` - never a fabricated figure.

#[cfg(any(target_os = "macos", target_os = "windows"))]
use std::process::Command;

/// `(private, shared, resident)` bytes for the current process, or `None` when
/// the platform probe fails.
pub fn Memory() -> Option<(u64, u64, u64)> {
	#[cfg(target_os = "macos")]
	{
		let Output = Command::new("ps")
			.args(["-o", "rss=", "-p", &std::process::id().to_string()])
			.output()
			.ok()?;

		let Text = String::from_utf8_lossy(&Output.stdout);

		let Resident = Text
			.split_whitespace()
			.next()
			.and_then(|Value| Value.parse::<u64>().ok())
			.map(|Kilobytes| Kilobytes * 1024)?;

		return Some((Resident, 0, Resident));
	}

	#[cfg(target_os = "windows")]
	{
		let Output = Command::new("tasklist")
			.args([
				"/FI",
				&format!("PID eq {}", std::process::id()),
				"/FO",
				"CSV",
				"/NH",
			])
			.output()
			.ok()?;

		let Text = String::from_utf8_lossy(&Output.stdout);

		let MemoryField = Text.split(',').nth(4)?;

		let Kilobytes = MemoryField
			.chars()
			.filter(|Character| Character.is_ascii_digit())
			.collect::<String>()
			.parse::<u64>()
			.ok()?;

		let Resident = Kilobytes * 1024;

		return Some((Resident, 0, Resident));
	}

	#[cfg(target_os = "linux")]
	{
		let Content = std::fs::read_to_string("/proc/self/statm").ok()?;

		let Parts:Vec<&str> = Content.split_whitespace().collect();

		let PageSize:u64 = 4096;

		let Resident = Parts
			.get(1)
			.and_then(|Value| Value.parse::<u64>().ok())
			.map(|Pages| Pages * PageSize)?;

		let Shared = Parts
			.get(2)
			.and_then(|Value| Value.parse::<u64>().ok())
			.unwrap_or(0)
			* PageSize;

		return Some((Resident.saturating_sub(Shared), Shared, Resident));
	}

	#[allow(unreachable_code)]
	None
}

/// Resident memory of the current process in megabytes (`0.0` when the probe
/// fails).
pub fn ResidentMegabytes() -> f64 {
	match Memory() {
		Some((_, _, Resident)) => Resident as f64 / (1024.0 * 1024.0),

		None => 0.0,
	}
}

/// Average CPU share of the current process as a percentage since it started
/// (`ps -o %cpu=` on macOS, `/proc/self/stat` ticks over `/proc/uptime` on
/// Linux; `0.0` elsewhere or on a failed probe).
pub fn CpuPercent() -> f64 {
	#[cfg(target_os = "macos")]
	{
		let Output = match Command::new("ps")
			.args(["-o", "%cpu=", "-p", &std::process::id().to_string()])
			.output()
		{
			Ok(Output) => Output,

			Err(_) => {
				return 0.0;
			},
		};

		let Text = String::from_utf8_lossy(&Output.stdout);

		return Text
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

		let Fields:Vec<&str> = AfterComm.split_whitespace().collect();

		let TicksPerSecond = 100.0;

		let UserTicks = Fields
			.get(11)
			.and_then(|Value| Value.parse::<f64>().ok())
			.unwrap_or(0.0);

		let SystemTicks = Fields
			.get(12)
			.and_then(|Value| Value.parse::<f64>().ok())
			.unwrap_or(0.0);

		let StartTicks = Fields
			.get(19)
			.and_then(|Value| Value.parse::<f64>().ok())
			.unwrap_or(0.0);

		let ElapsedSeconds = Uptime - StartTicks / TicksPerSecond;

		if ElapsedSeconds <= 0.0 {
			return 0.0;
		}

		return ((UserTicks + SystemTicks) / TicksPerSecond) / ElapsedSeconds
			* 100.0;
	}

	#[allow(unreachable_code)]
	0.0
}
