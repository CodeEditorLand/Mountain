//! # LibraryMountain::IPC::WindAdvancedSync::Operations::SynchronizeDocuments: document-sync loop
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync)`: loops on a 5 s interval, fetches pending
//!   changes, applies each one, updates sync status, and logs per-cycle
//!   success/error counts and duration.
//! - `MUST` slow the interval to 30 s once three consecutive apply failures
//!   accumulate and restore 5 s when a cycle applies at least one change.
//! - Refuses per-change apply failures by logging them and counting them in
//!   `error_count` (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Does not retry failed changes or terminate the loop.
//! - Does not key the 30 s interval on failed cycles: the counter counts
//!   consecutive failed changes, and any successful change resets it.
//! - Does not persist or export the per-cycle metrics; they go to `dev_log!`
//!   only.

/// Runs the document-sync loop for `Sync` until the task is cancelled.
///
/// Each tick fetches pending changes, applies each change, and calls
/// `UpdateSyncStatus`; three consecutive apply failures move the interval to
/// 30 s, and any successful change restores 5 s.
pub(crate) async fn Fn(Sync: &WindAdvancedSync) {
	let mut interval = interval(Duration::from_secs(5));

	let mut consecutive_failures = 0;

	loop {
		interval.tick().await;

		dev_log!("ipc-verbose", "Synchronizing documents");

		// Circuit breaker: slow the interval after repeated apply failures.
		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let sync_start = Clock.Uptime();

		let mut success_count = 0;

		let mut error_count = 0;

		// Get document changes from Wind
		let changes = Sync.GetPendingChanges().await;

		// Apply changes to Mountain
		for change in changes {
			match Sync.ApplyDocumentChange(change).await {
				Ok(_) => success_count += 1,

				Err(e) => {
					error_count += 1;

					dev_log!(
						"ipc",
						"error: [WindAdvancedSync] Failed to apply document \
						 change: {}",
						e
					);

					// Count consecutive failures; the breaker trips at
					// three.
					consecutive_failures += 1;

					if consecutive_failures >= 3 {
						dev_log!(
							"lifecycle",
							"Too many consecutive failures, slowing sync \
							 interval"
						);

						// Reduce sync frequency to 30-second interval to
						// prevent system overload
						// during persistent error conditions (circuit breaker
						// pattern).
						interval =
							tokio::time::interval(Duration::from_secs(30));
					}
				},
			}
		}

		// Reset failure counter on successful operations
		if success_count > 0 {
			consecutive_failures = 0;

			// Restore normal sync frequency to 5-second interval after
			// successful recovery.
			interval = tokio::time::interval(Duration::from_secs(5));
		}

		// Update sync status
		Sync.UpdateSyncStatus().await;

		// Per-cycle metrics for the dev log.

		dev_log!(
			"ipc-verbose",
			"[WindAdvancedSync] Document sync completed: {} success, {} \
			 errors, {:.2}ms",
			success_count,
			error_count,
			Clock.Uptime().saturating_sub(sync_start).as_millis()
		);
	}
}

use std::time::Duration;

use tokio::time::interval;

use crate::{
	IPC::WindAdvancedSync::UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
	dev_log,
};
