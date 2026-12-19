//! # Mountain::Binary::Build::DNSCommands::StartupTime::Init: record the bind instant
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

use std::time::{SystemTime, UNIX_EPOCH};

use super::Const;

/// Records the current UTC wall clock as the DNS bind instant once.
pub fn Fn() {
	let now_iso = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|d| {
			let secs = d.as_secs();

			let hh = (secs % 86400) / 3600;

			let mm = (secs % 3600) / 60;

			let ss = secs % 60;

			format!("T{:02}:{:02}:{:02}Z", hh, mm, ss)
		})
		.unwrap_or_else(|_| "unknown".to_string());

	let _ = Const.set(now_iso);
}
