//! # LibraryMountain::IPC::WindAdvancedSync::Operations::BroadcastUpdates: emit updates to
//! subscribers
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync, updates:Vec<RealTimeUpdate>) -> Result<(),
//!   String>`: for each update, emits it on `real-time-update-<subscriber>` for
//!   every subscriber registered under `update.Target`.
//! - `MUST NOT` emit for a target with no subscribers (mechanism: `match` on
//!   the subscriber lookup).
//!
//! ## Limits
//!
//! - Never returns `Err`: an emit failure is logged per subscriber and the
//!   function still returns `Ok(())`.
//! - Does not retry a failed emit and does not await delivery.
//! - Recovers a poisoned `real_time_updates` lock by taking the inner guard.

/// Emits each update to every subscriber of its target.
///
/// # Errors
/// Never returns `Err`; emit failures are logged and the `Result` is retained
/// for callers that propagate errors.
pub(crate) async fn Fn(
	Sync:&WindAdvancedSync,

	updates:Vec<RealTimeUpdate>,
) -> Result<(), String> {

	for update in updates {
		// Get subscribers for this target

		// Broadcast to all subscribers for this target
		match {
			#[cfg(not(feature = "ReactorWindSync"))]
			{
				let rt = Sync
					.real_time_updates
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn);

				rt.Subscribers.get(&update.Target).cloned()
			}

			#[cfg(feature = "ReactorWindSync")]
			{
				Sync.real_time_updates.Read(|Manager| {
					Manager.Subscribers.get(&update.Target).cloned()
				})
			}
		} {
			Some(subscriber_list) => {
				for subscriber in subscriber_list {
					match Sync.runtime.Environment.ApplicationHandle.emit(
						&format!("real-time-update-{}", subscriber),

						&update,
					) {
						Err(e) => {
							dev_log!(
								"ipc",

								"error: [WindAdvancedSync] Failed to \
								 broadcast to {}: {}",
								subscriber,

								e
							);
						},

						Ok(_) => {},
					}
				}
			},

			None => {},
		}
	}

	Ok(())
}

use tauri::Emitter;

use crate::{
	IPC::WindAdvancedSync::UI::{
		RealTimeUpdate::UIRealTimeUpdate as RealTimeUpdate,
		WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
	},
	dev_log,
};
