//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::StartupTime::Init: record the bind instant
//!
//! ## Contract
//!
//! - `Fn()`: captures `SystemTime::now` since `UNIX_EPOCH`, formats the UTC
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
		SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|d| {
				let secs = d.as_secs();

				format!(
					"T{:02}:{:02}:{:02}Z",

					((secs % 86400) / 3600),

					((secs % 3600) / 60),

					(secs % 60)
				)
			})
			.unwrap_or_else(|_| "unknown".to_string()),
	);
}

use std::time::{SystemTime, UNIX_EPOCH};

use super::Const::Const;
