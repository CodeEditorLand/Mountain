//! # LibraryMountain::ProcessManagement::CocoonManagement::State::GetCocoonPID: read the supervisor PID
//!
//! ## Contract
//!
//! - `Fn() -> Option<u32>`: returns the current PID from the `"cocoon"` supervisor snapshot,
//!   or `None` when no child is observable.
//!
//! ## Limits
//!
//! - Does not prove the process is alive beyond the supervisor snapshot.

/// Return the Cocoon child process's OS PID, or `None` if no child is observable.
pub fn Fn() -> Option<u32> {
	Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn("cocoon")
		.and_then(|Snapshot| Snapshot.PID)
}
