//! # Mountain::Binary::Build::PostHogPlugin::CaptureHandler
//!
//! ## What this is
//!
//! Captures a `land:mountain:handler:complete` event for one IPC handler
//! invocation: `Feature` is the Mountain-side route key, `DurationMs` measures
//! the handler body only, and `Successful` reports whether it returned `Ok(_)`;
//! the Feature Parity dashboard pivots `Feature` to compare Mountain vs Cocoon
//! handler latency.
//!
//! ## What it refuses
//!
//! - Any emission when capture is not allowed: returns early.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, CaptureEvent};

pub fn Fn(Feature:&str, DurationMs:u64, Successful:bool) {
	if !CaptureAllowed::Fn() {
		return;
	}

	let DurationString = format!("{}", DurationMs);

	let OkString = if Successful { "true" } else { "false" };

	CaptureEvent::Fn(
		"land:mountain:handler:complete",
		Some(vec![
			("feature", Feature),
			("duration_ms", &DurationString),
			("ok", OkString),
		]),
	);
}
