//! # LibraryMountain::IPC::WindAdvancedSync::Operations::BroadcastRealTimeUpdates: 100 ms update
//! broadcast loop
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync)`: loops on a 100 ms interval; while
//!   `Subscribers` is empty it ticks as a no-op, otherwise it drains
//!   `UpdateQueue` through `GetPendingUpdates` and calls `BroadcastUpdates`
//!   with the pending updates.
//! - `MUST NOT` drain `UpdateQueue` while no subscriber is registered
//!   (mechanism: `continue` after the `Subscribers.is_empty()` test).
//!
//! ## Limits
//!
//! - Runs until the task is cancelled; no stop condition exists.
//! - Logs a broadcast failure and continues; the updates are already drained
//!   and are not retried.
//! - Recovers a poisoned `real_time_updates` lock by taking the inner guard.

/// Runs the 100 ms real-time broadcast loop for `Sync`.
pub(crate) async fn Fn(Sync:&WindAdvancedSync) {

	let mut interval = interval(Duration::from_millis(100));

	loop {
		interval.tick().await;

		// Fast-path: when no subscribers are registered the queue
		// can never reach a consumer. Skip the lock-and-drain path
		// entirely so the 100ms tick is a true no-op until Sky
		// registers a subscriber. This keeps the shared Tauri IPC
		// channel free for keystrokes during extension boot.
		{
			#[cfg(not(feature = "ReactorWindSync"))]
			{
				if Sync
					.real_time_updates
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn)
					.Subscribers
					.is_empty()

				{
					continue;
				}
			}

			#[cfg(feature = "ReactorWindSync")]
			{
				if Sync
					.real_time_updates
					.Read(|Manager| Manager.Subscribers.is_empty())

				{
					continue;
				}
			}
		}

		let updates = Sync.GetPendingUpdates().await;

		if !updates.is_empty() {
			// Broadcast updates to subscribers
			match Sync.BroadcastUpdates(updates).await {
				Err(e) => {
					dev_log!(
						"ipc",

						"error: [WindAdvancedSync] Failed to broadcast \
						 updates: {}",
						e
					);
				},

				Ok(_) => {},
			}
		}
	}
}

use std::time::Duration;

use tokio::time::interval;

use crate::{
	IPC::WindAdvancedSync::UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
	dev_log,
};
