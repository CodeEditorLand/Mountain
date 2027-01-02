//! # LibraryMountain::Binary::Shutdown::SchedulerShutdown: stops the Echo task scheduler after taking exclusive ownership of it
//!
//! ## Contract
//!
//! - `SchedulerShutdown(<SchedulerForShutdown>) -> Result<(), String>`: takes
//!   exclusive ownership of the `Arc<Echo::Scheduler::EchoScheduler>` and
//!   awaits `Stop()`, which signals every worker to stop and waits at most
//!   `StopTimeout` per worker.
//! - Refuses a scheduler still shared elsewhere: `Err("Scheduler not
//!   exclusively owned")` (mechanism: `Arc::try_unwrap`/`match`).
//!
//! ## Limits
//!
//! - Straggler workers that exceed `StopTimeout` are abandoned with a warning
//!   inside `Scheduler::Stop`, not reported to the caller.
//! - Does not wait for tasks beyond the per-worker `StopTimeout`.

/// Stops the Echo task scheduler after taking exclusive ownership of it.
///
/// # Errors
///
/// Returns `Err("Scheduler not exclusively owned")` when another `Arc` clone
/// still references the scheduler.
pub async fn SchedulerShutdown(
	SchedulerForShutdown: Arc<Scheduler>,
) -> Result<(), String> {
	dev_log!("lifecycle", "[Shutdown] [Scheduler] Stopping Echo scheduler...");

	// Try to get exclusive ownership for shutdown
	match Arc::try_unwrap(SchedulerForShutdown) {
		Ok(mut Scheduler) => {
			Scheduler.Stop().await;

			dev_log!(
				"lifecycle",
				"[Shutdown] [Scheduler] Echo scheduler stopped successfully."
			);

			Ok(())
		},

		Err(_) => Err("Scheduler not exclusively owned".to_string()),
	}
}

use std::sync::Arc;

use Echo::Scheduler::EchoScheduler as Scheduler;

use crate::dev_log;
