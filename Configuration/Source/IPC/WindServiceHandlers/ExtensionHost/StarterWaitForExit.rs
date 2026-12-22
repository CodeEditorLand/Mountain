//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::StarterWaitForExit: `extensionHostStarter:waitForExit` handler
//!
//! ## Contract
//!
//! - `Fn(_Arguments) -> Result<Value, String>`: waits until the Cocoon PID
//!   disappears or changes, polling every 250 ms for up to 30 s, and answers `{
//!   "code": null, "signal": null }`.
//! - `MUST` answer immediately when no Cocoon PID exists and answer the same
//!   shape at the 30 s cap.
//!
//! ## Limits
//!
//! - Does not report the real exit code or signal; both stay `null`.
//! - Never returns `Err` and ignores `_Arguments`.

use std::time::Duration;

use serde_json::{Value, json};

use crate::ProcessManagement::CocoonManagement::GetCocoonPID;

/// How long one wait may hold before answering.
const Cap_Seconds:u64 = 30;

/// Poll interval.
const Poll_Millis:u64 = 250;

/// Waits for the Cocoon PID to disappear or change, up to 30 s, and answers
/// the null exit-info shape.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	let Started = match GetCocoonPID() {
		Some(PID) => PID,

		None => {
			return Ok(json!({ "code": null, "signal": null }));
		},
	};

	let Deadline =
		tokio::time::Instant::now() + Duration::from_secs(Cap_Seconds);

	while tokio::time::Instant::now() < Deadline {
		match GetCocoonPID() {
			Some(PID) if PID == Started => {
				tokio::time::sleep(Duration::from_millis(Poll_Millis)).await;
			},

			_ => {
				break;
			},
		}
	}

	Ok(json!({ "code": null, "signal": null }))
}
