//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::PollCocoonExit: read supervisor liveness
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns
//!   `Hosted::Platform::Process::Supervisor::Runtime::Query::Is_Running::Fn("
//!   cocoon")`, which is true while the named supervisor has an observable
//!   child (`Starting`, `Ready` or `Stopping` with a known PID).
//!   Shutdown/close/reload call it to observe an exit without waiting for the
//!   health monitor tick; the supervisor actor already observes the real exit
//!   immediately and records it in the snapshot's `Last_Exit` before the
//!   snapshot leaves the running phase.
//!
//! ## Limits
//!
//! - Quiet read: no log line when the child is absent or running.

/// Returns whether the shared supervisor still has an observable `"cocoon"`
/// child.
pub async fn Fn() -> bool {
	Hosted::Platform::Process::Supervisor::Runtime::Query::Is_Running::Fn(
		"cocoon",
	)
}
