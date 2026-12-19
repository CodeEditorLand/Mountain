//! # Mountain::Environment::Utility::ProcessMetrics: process memory and CPU sampling
//!
//! ## Contract
//!
//! - `Memory() -> Option<(u64, u64, u64)>`: returns `(private, shared,
//!   resident)` bytes for the current process from `ps` (macOS), `tasklist`
//!   (Windows) or `/proc/self/statm` (Linux); `None` when the probe fails.
//! - `ResidentMegabytes() -> f64`: resident bytes in MiB, `0.0` on failure.
//! - `CpuPercent() -> f64`: average CPU percentage since process start (`ps -o
//!   %cpu=` on macOS, `/proc/self/stat` over `/proc/uptime` on Linux), `0.0` on
//!   failure or unsupported platforms.
//! - Refuses a failed probe or unsupported platform with `None` or `0.0`
//!   (mechanism: `Option`/`match`), never a fabricated figure.
//!
//! ## Limits
//!
//! - On macOS and Windows `private` is reported as `resident` and `shared` as
//!   `0`.
//! - CPU is an average since process start, not an instantaneous sample; Linux
//!   assumes 100 clock ticks per second and 4096-byte pages.
//! - `CpuPercent` returns `0.0` on Windows.
//! - Shells out to `ps`/`tasklist` on macOS and Windows.
//!
//! Because: one probe feeds both process memory queries and status metrics.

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
