//! # LibraryMountain::Environment::Core::Utility::ProcessMetrics::CPUPercent: fn

/// Average CPU share of the current process as a percentage since it started
/// (`ps -o %cpu=` on macOS, `/proc/self/stat` ticks over `/proc/uptime` on
/// Linux; `0.0` elsewhere or on a failed probe).
pub fn Fn() -> f64 {

	#[cfg(target_os = "macos")]
	{
		return String::from_utf8_lossy(
			&(match crate::ProcessManagement::HiddenCommand::Std("ps")
				.args(["-o", "%cpu=", "-p", &std::process::id().to_string()])
				.output()
			{
				Ok(Output) => Output,

				Err(_) => {
					return 0.0;
				},
			})
			.stdout,
		)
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

	#[allow(unreachable_code)]
	0.0
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
use std::process::Command;
