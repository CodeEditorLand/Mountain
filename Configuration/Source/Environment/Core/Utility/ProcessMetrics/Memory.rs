//! # LibraryMountain::Environment::Core::Utility::ProcessMetrics::Memory: `(private, shared, resident)` bytes for the current process, or `None` when the platform probe fails

/// `(private, shared, resident)` bytes for the current process, or `None` when
/// the platform probe fails.
pub fn Fn() -> Option<(u64, u64, u64)> {
	#[cfg(target_os = "macos")]
	{
		let Output = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("ps").With_Arguments([
				String::from("-o"),
				String::from("rss="),
				String::from("-p"),
				std::process::id().to_string(),
			]),
			&Hosted::Process::Cancellation::New(),
		)
		.ok()?;

		let Text = Output.Stdout.Text();

		let Resident = Text
			.split_whitespace()
			.next()
			.and_then(|Value| Value.parse::<u64>().ok())
			.map(|Kilobytes| Kilobytes * 1024)?;

		return Some((Resident, 0, Resident));
	}

	#[cfg(target_os = "windows")]
	{
		let Output = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("tasklist").With_Arguments([
				String::from("/FI"),
				format!("PID eq {}", std::process::id()),
				String::from("/FO"),
				String::from("CSV"),
				String::from("/NH"),
			]),
			&Hosted::Process::Cancellation::New(),
		)
		.ok()?;

		let Text = Output.Stdout.Text();

		let MemoryField = Text.split(',').nth(4)?;

		let Resident = MemoryField
			.chars()
			.filter(|Character| Character.is_ascii_digit())
			.collect::<String>()
			.parse::<u64>()
			.ok()?
			* 1024;

		return Some((Resident, 0, Resident));
	}

	#[cfg(target_os = "linux")]
	{
		let Content = std::fs::read_to_string("/proc/self/statm").ok()?;

		let Parts: Vec<&str> = Content.split_whitespace().collect();

		let PageSize: u64 = 4096;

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
