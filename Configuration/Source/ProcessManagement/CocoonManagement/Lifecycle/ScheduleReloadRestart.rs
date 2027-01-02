//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::ScheduleReloadRestart: queue a reload respawn
//!
//! ## Contract
//!
//! - `Fn()`: queues a reload respawn after a timeout hard-kill through
//!   `Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Schedule_Reload_Restart::Fn("cocoon",
//!   1 s)`: clears suppression and force, increments the restart budget,
//!   records the restart time, moves the phase to `Backing_Off` and emits
//!   `Restart_Scheduled { Delay: 1 s }` through the supervisor's stored event
//!   sink, whose restart sender wakes the restart worker. `HardKillCocoon`
//!   stops the child without a natural exit, so the supervisor's exit policy
//!   never runs for this path; the direct schedule is the replacement.
//!
//! ## Limits
//!
//! - Best-effort: a full or closed restart channel is logged as a warning by
//!   the event sink; this call does not wait for the respawn.

/// Queues a reload respawn after a timeout hard-kill.
pub async fn Fn() {
	Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Schedule_Reload_Restart::Fn(
		"cocoon",

		std::time::Duration::from_secs(1),
	);
}
