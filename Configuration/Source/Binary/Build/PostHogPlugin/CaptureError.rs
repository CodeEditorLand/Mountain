//! # Mountain::Binary::Build::PostHogPlugin::CaptureError: error event emitter
//!
//! ## Contract
//!
//! - `Fn(<Tag>, <Message>)`: when capture is allowed, emits a
//!   `land:mountain:error` event with `error_tag` and `error_message`
//!   properties.
//! - Refuses emission when `CaptureAllowed::Fn()` is false (mechanism: early
//!   `if` return).
//!
//! ## Limits
//!
//! - Does not wait for or report delivery; `CaptureEvent::Fn` ignores the
//!   client result.
//! - Event name and property keys are the analytics wire contract.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, CaptureEvent};

/// Emits an error event with the given tag and message when capture is allowed.
pub fn Fn(Tag:&str, Message:&str) {
	if !CaptureAllowed::Fn() {
		return;
	}

	CaptureEvent::Fn(
		"land:mountain:error",
		Some(vec![("error_tag", Tag), ("error_message", Message)]),
	);
}
