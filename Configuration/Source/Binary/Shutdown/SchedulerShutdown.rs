//! # Mountain::Binary::Shutdown::SchedulerShutdown
//!
//! ## What this is
//!
//! Graceful shutdown of the Echo task scheduler: takes exclusive ownership,
//! stops accepting new tasks, completes in-progress ones and cleans up.
//!
//! ## What it refuses
//!
//! - A scheduler still shared elsewhere: `"Scheduler not exclusively owned"`.

use std::sync::Arc;

use Echo::Scheduler::Struct as Scheduler;

use crate::dev_log;

/// Stops the Echo task scheduler and cleans up its resources.
///
/// # Parameters
///
/// - `SchedulerForShutdown` - Arc-wrapped scheduler to shut down
///
/// # Returns
///
/// `Ok(())` on success, or `Err(String)` if shutdown fails.
///
/// ## Behaviour
///
/// - Stops accepting new tasks
/// - Completes in-progress tasks
/// - Cleans up scheduler resources
///
/// # Errors
///
/// Returns an error if the scheduler is not exclusively owned or stop fails.
pub async fn SchedulerShutdown(
	SchedulerForShutdown:Arc<Scheduler>,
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
