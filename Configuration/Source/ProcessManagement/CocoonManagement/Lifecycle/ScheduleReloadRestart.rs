//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::ScheduleReloadRestart: queue a reload respawn
//!
//! ## Contract
//!
//! - `Fn()`: queues a reload respawn after a timeout hard-kill through
//!   `Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Schedule_Reload_Restart::Fn("cocoon",
//!   1 s)`: clears suppression and force, increments the restart budget,
//!   records the restart time, moves the phase to `Backing_Off`, emits
//!   `Restart_Scheduled { Delay: 1 s }` through the supervisor's stored event
//!   sink and delivers the delay to the `"cocoon"` respawn worker.
//!   `HardKillCocoon` stops the child without a natural exit, so the
//!   supervisor's exit policy never runs for this path; the direct schedule is
//!   the replacement.
//!
//! ## Limits
//!
//! - Best-effort: when no respawn worker is installed only the event is
//!   emitted; this call does not wait for the respawn.

/// Queues a reload respawn after a timeout hard-kill.
pub async fn Fn() {
	Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Schedule_Reload_Restart::Fn(
		"cocoon",

		std::time::Duration::from_secs(1),
	);
}
