//! # Mountain::Binary::Build::PostHogPlugin::CaptureError
//!
//! ## What this is
//!
//! Emits an error event under `land:mountain:error` with `error_tag` and
//! `error_message`; the Errors & Reliability dashboard rolls these up alongside
//! Cocoon/Sky errors via `event LIKE 'land:%:error'`.
//!
//! ## What it refuses
//!
//! - Any emission when capture is not allowed: returns early.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, CaptureEvent};

pub fn Fn(Tag:&str, Message:&str) {
	if !CaptureAllowed::Fn() {
		return;
	}

	CaptureEvent::Fn(
		"land:mountain:error",
		Some(vec![("error_tag", Tag), ("error_message", Message)]),
	);
}
