//! # StartupTime::Init: record the bind instant
//!
//! ## What this is
//!
//! Captures the wall-clock moment the Hickory server bound its UDP socket and
//! stores it as `T{HH}:{MM}:{SS}Z`.
//!
//! ## What it refuses
//!
//! - A second write: the cell swallows later calls, so the first bind is the
//!   one the webview sees.

use std::time::{SystemTime, UNIX_EPOCH};

use super::Const;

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
