//! # Mountain::Binary::Build::PostHogPlugin::CaptureHandler: handler completion
//!
//! ## Contract
//!
//! - `Fn(<Feature>, <DurationMs>, <Successful>)`: when capture is allowed,
//!   emits `land:mountain:handler:complete` with `feature`, `duration_ms` as a
//!   decimal string and `ok` as `"true"` or `"false"`.
//! - Refuses emission when `CaptureAllowed::Fn()` is false (mechanism: early
//!   `if` return).
//!
//! ## Limits
//!
//! - Records only what the caller passes; it does not measure the duration or
//!   decide success.
//! - Does not wait for or report delivery.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, CaptureEvent};

/// Emits a handler completion event with the feature key, duration and success
/// flag.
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
