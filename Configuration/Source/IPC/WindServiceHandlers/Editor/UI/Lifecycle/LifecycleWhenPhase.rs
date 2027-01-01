//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Lifecycle::LifecycleWhenPhase: wait for a lifecycle phase
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `lifecycle:whenPhase`; awaits `PhaseNotify` until the phase reaches
//!   argument 0 (unsigned integer, default 1) and returns `null`.
//! - `MUST` return `null` immediately when the current phase is already at or
//!   above the requested phase (mechanism: `if` on `GetPhase() >=
//!   RequestedPhase`).
//! - `MUST` stop waiting after 30 seconds and still return `null` (mechanism:
//!   `tokio::time::timeout`, result discarded).
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - A transition that lands between the phase check and `notified().await` is
//!   not replayed (`notify_waiters` stores no permit), so the call waits out
//!   the 30 s timeout and returns `null`.
//! - The requested phase is truncated to `u8` (`as u8`), so values above 255
//!   wrap.

/// Waits for the requested lifecycle phase, bounded at 30 seconds.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let RequestedPhase = ArgU64Or(&Arguments, 0, 1) as u8;

	let Lifecycle = &RunTime.Environment.ApplicationState.Feature.Lifecycle;

	if Lifecycle.GetPhase() >= RequestedPhase {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"UI:LifecycleWhenPhase",
			),
		);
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

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:LifecycleWhenPhase",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgU64Or::Fn as ArgU64Or,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
