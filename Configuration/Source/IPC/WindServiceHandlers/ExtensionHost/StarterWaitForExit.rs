//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterWaitForExit
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:waitForExit`: resolves when the Cocoon
//! extension host process is gone (its PID disappears or changes), polling
//! every 250 ms for up to 30 s; answers the exit-info shape
//! `{code: null, signal: null}`. A host that never started resolves at once.
//!
//! ## What it refuses
//!
//! - Waiting past the cap: after 30 s the call answers the exit-info shape
//!   rather than holding the starter's caller open forever.
//! - Real exit codes: Cocoon's reaper is Mountain's own lifecycle, so the
//!   code/signal stay null; only the exit event itself is observed.

use std::time::Duration;

use serde_json::{Value, json};

use crate::ProcessManagement::CocoonManagement::GetCocoonPID;

/// How long one wait may hold before answering.
const Cap_Seconds:u64 = 30;

/// Poll interval.
const Poll_Millis:u64 = 250;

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
