//! # Mountain::IPC::WindServiceHandlers::UI::LifecycleWhenPhase
//!
//! ## What this is
//!
//! Wire method `lifecycle:whenPhase`: awaits `LifecyclePhaseState::PhaseNotify`
//! until the requested phase (argument 0, default 1) is reached instead of
//! polling; each forward transition calls `notify_waiters()`. Hard cap at 30 s.
//!
//! ## What it refuses
//!
//! - A phase already reached: returns immediately; the 30 s timeout yields
//!   `null` without error.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_u64_or,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let RequestedPhase = arg_u64_or(&Arguments, 0, 1) as u8;

	let Lifecycle = &RunTime.Environment.ApplicationState.Feature.Lifecycle;

	if Lifecycle.GetPhase() >= RequestedPhase {
		return Ok(Value::Null);
	}

	let Notify = Lifecycle.PhaseNotify.clone();

	let _ = tokio::time::timeout(std::time::Duration::from_secs(30), async {
		loop {
			Notify.notified().await;

			if Lifecycle.GetPhase() >= RequestedPhase {
				break;
			}
		}
	})
	.await;

	Ok(Value::Null)
}
