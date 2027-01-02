//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::PrepareReloadRestart: arm a reload restart
//!
//! ## Contract
//!
//! - `Fn()`: delegates to
//!   `Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Prepare_Reload_Restart::Fn("cocoon")`,
//!   preparing a user-initiated reload by clearing the shutdown suppression and
//!   requesting one restart even when the crash-loop budget is exhausted.
//!
//! ## Limits
//!
//! - Only arms the supervisor flags; the supervisor's restart policy decides
//!   the respawn when the child exits.

/// Prepares a user-initiated reload: clears the shutdown suppression and
/// requests one restart even when the crash-loop budget is exhausted.
pub async fn Fn() {
	Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Prepare_Reload_Restart::Fn("cocoon");
}
