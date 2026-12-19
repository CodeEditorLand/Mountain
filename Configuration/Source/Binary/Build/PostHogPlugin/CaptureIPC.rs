//! # Mountain::Binary::Build::PostHogPlugin::CaptureIPC: IPC dispatch event emitter
//!
//! ## Contract
//!
//! - `Fn(<Method>)`: when capture is allowed, emits `land:mountain:ipc:invoke`
//!   with the wire `method` property.
//! - Refuses emission when capture is disallowed (mechanism: early `if` return)
//!   or when no PostHog client is installed (mechanism: `CaptureEvent::Fn`
//!   early return).
//!
//! ## Limits
//!
//! - Does not measure handler duration or emit
//!   `land:mountain:handler:complete`; `CaptureHandler::Fn` owns that event.
//! - Does not wait for or report event delivery.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, CaptureEvent};

/// Emits `land:mountain:ipc:invoke` with the wire method name when capture is
/// allowed.
pub fn Fn(Method:&str) {
	if !CaptureAllowed::Fn() {
		return;
	}

	CaptureEvent::Fn(
		"land:mountain:ipc:invoke",
		Some(vec![("method", Method)]),
	);
}
