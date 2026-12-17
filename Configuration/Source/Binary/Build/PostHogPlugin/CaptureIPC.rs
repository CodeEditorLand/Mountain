//! # Mountain::Binary::Build::PostHogPlugin::CaptureIPC
//!
//! ## What this is
//!
//! IPC dispatch instrumentation: emits `land:mountain:ipc:invoke` with the
//! wire `method` name; pair with `CaptureHandler::Fn` to also stamp
//! `land:mountain:handler:complete` with `duration_ms`.
//!
//! ## What it refuses
//!
//! - Any emission when capture is not allowed: returns early.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, CaptureEvent};

pub fn Fn(Method:&str) {
	if !CaptureAllowed::Fn() {
		return;
	}

	CaptureEvent::Fn(
		"land:mountain:ipc:invoke",
		Some(vec![("method", Method)]),
	);
}
