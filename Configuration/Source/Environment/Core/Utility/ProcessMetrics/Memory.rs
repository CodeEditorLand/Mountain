//! # LibraryMountain::Environment::Core::Utility::ProcessMetrics::Memory: `(private, shared, resident)` bytes for the current process, or `None` when the platform probe fails
//!
//! ## Contract
//!
//! - `Fn() -> Option<(u64, u64, u64)>`: `(private, shared, resident)` bytes for
//!   the current process from `ps` on macOS, `tasklist` on Windows (both through
//!   `Hosted::Process::Run::Block`) or `/proc/self/statm` on Linux; `None` on a
//!   failed probe. macOS and Windows report `private = resident` and `shared = 0`.
//!
//! ## Limits
//!
//! - Owner gap: `Hosted::Platform::Process::Usage::Read::Fn` exposes only
//!   `CPU_Millis` and `Peak_Memory_Bytes` (high-water resident), not current
//!   private/shared/resident bytes; replacing these probes with Usage would
//!   change values and lose the private/shared split, so `ps`/`tasklist` stay on
//!   the shared runner. Linux memory assumes 4096-byte pages.

/// `(private, shared, resident)` bytes for the current process, or `None` when
/// the platform probe fails.
pub fn Fn() -> Option<(u64, u64, u64)> {
	#[cfg(target_os = "macos")]
	{
		let Output = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("ps").With_Arguments([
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
			&Hosted::Process::Specification::Specification::New("tasklist").With_Arguments([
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
