//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::SuppressRestart: suppress respawn
//!
//! ## Contract
//!
//! - `Fn()`: delegates to
//!   `Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Suppress_Restart::Fn("cocoon")`,
//!   marking the current exit deliberate so the supervisor's restart policy
//!   refuses to schedule a respawn and emits `Restart_Refused { Suppressed }`.
//!   Used by shutdown and close.
//!
//! ## Limits
//!
//! - Clears the one-shot force flag; does not touch the running child.

/// Marks the current exit as deliberate so the supervisor does not respawn.
pub async fn Fn() {
	Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Suppress_Restart::Fn("cocoon");
}
