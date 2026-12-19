//! # Mountain::IPC::WindAdvancedSync::BroadcastUpdates
//!
//! ## What this is
//!
//! Emits each queued real-time update to every subscriber registered for its
//! target via the `real-time-update-{subscriber}` Tauri event channel.
//!
//! ## What it refuses
//!
//! - Emission failures: logged as errors; targets without subscribers are
//!   skipped.

use tauri::Emitter;

use crate::{
	IPC::WindAdvancedSync::{RealTimeUpdate, WindAdvancedSync},
	dev_log,
};

pub(crate) async fn Fn(
	Sync:&WindAdvancedSync,

	updates:Vec<RealTimeUpdate>,
) -> Result<(), String> {
	for update in updates {
		// Get subscribers for this target
		let subscribers = {
			let rt = Sync
				.real_time_updates
				.lock()
				.unwrap_or_else(|e| e.into_inner());

			rt.Subscribers.get(&update.Target).cloned()
		};

		// Broadcast to all subscribers for this target
		match subscribers {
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
