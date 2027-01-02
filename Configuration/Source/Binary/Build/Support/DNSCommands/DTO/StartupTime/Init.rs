//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::StartupTime::Init: record the bind instant
//!
//! ## Contract
//!
//! - `Fn()`: captures `Hosted::Time` wall-clock milliseconds, formats the UTC
//!   time as `T{HH}:{MM}:{SS}Z` and stores it in `Const`; a clock before the
//!   epoch stores `"unknown"`.
//! - `MUST NOT` overwrite an existing value: the `OnceCell::set` result is
//!   discarded, so the first bind wins (mechanism: `OnceCell`).
//!
//! ## Limits
//!
//! - Second precision only, and no date component.
//! - In-memory only; the value is not persisted.

/// Records the current UTC wall clock as the DNS bind instant once.
pub fn Fn() {
	let _ = Const.set(
		Hosted::Time::Unix_Millis::Checked(
			Hosted::Time::System_Clock::System_Clock::System_Time_Now(),
		)
		.map(|Millis| {
			let secs = Millis / 1000;

			format!(
				"T{:02}:{:02}:{:02}Z",
				((secs % 86400) / 3600),
				((secs % 3600) / 60),
				(secs % 60)
			)
		})
		.unwrap_or_else(|| "unknown".to_string()),
	);
}

use super::Const::Const;
