//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::AllowRestart: re-enable restarts
//!
//! ## Contract
//!
//! - `Fn()`: delegates to
//!   `Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Allow_Restart::Fn("cocoon")`, which
//!   re-enables automatic restarts after a close whose notification failed:
//!   resets the restart budget and clears suppression and the one-shot force
//!   flag.
//!
//! ## Limits
//!
//! - Does not spawn a child by itself; the next `InitializeCocoon` /
//!   `LaunchAndManageCocoonSideCar` call spawns through the supervisor.

/// Re-enables automatic restarts after a close whose notification failed.
pub async fn Fn() {
	Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Allow_Restart::Fn("cocoon");
}
