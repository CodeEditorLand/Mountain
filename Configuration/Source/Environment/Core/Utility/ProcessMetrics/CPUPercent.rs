//! # LibraryMountain::Environment::Core::Utility::ProcessMetrics::CPUPercent: average CPU share of the current process as a percentage since it started

/// Average CPU share of the current process as a percentage since it started
/// (`Hosted::Platform::Process::Usage::Read::Fn().CPU_Millis` over the
/// `Hosted::Platform::Process::Native::Current_Created_At::Fn()` to system-now
/// elapsed interval on Windows, Linux and macOS; `0.0` elsewhere or on a failed
/// probe).
pub fn Fn() -> f64 {
	let Some(Created) = Hosted::Platform::Process::Native::Current_Created_At::Fn()
	else {
		return 0.0;
	};

	let Some(Cpu_Millis) = Hosted::Platform::Process::Usage::Read::Fn().CPU_Millis
	else {
		return 0.0;
	};

	let Now = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_millis() as u64)
		.unwrap_or(0);

	Average_Percent(Cpu_Millis, Now.saturating_sub(Created))
}

/// Average CPU percentage from cumulative CPU milliseconds over elapsed
/// milliseconds; `0.0` when the elapsed interval is zero.
fn Average_Percent(Cpu_Millis: u64, Elapsed_Millis: u64) -> f64 {
	if Elapsed_Millis == 0 {
		return 0.0;
	}

	Cpu_Millis as f64 / Elapsed_Millis as f64 * 100.0
}

#[cfg(test)]
mod Test {
	use super::Average_Percent;

	#[test]
	fn Average_Percent_Is_Ratio_And_Zero_Elapsed_Fails_To_Zero() {
		assert_eq!(Average_Percent(0, 0), 0.0);

		assert_eq!(Average_Percent(500, 1_000), 50.0);

		assert_eq!(Average_Percent(2_000, 1_000), 200.0);

		let Value = Average_Percent(1, 3);

		assert!(Value.is_finite(), "{Value}");

		assert!(Value >= 0.0, "{Value}");
	}
}

#[cfg(test)]
mod Tests {
	use super::Fn as CPUPercent;

	#[test]
	fn ReportsFiniteNonNegativeAverage() {
		let Value = CPUPercent();

		assert!(Value.is_finite(), "{Value}");

		assert!(Value >= 0.0, "{Value}");
	}
}
