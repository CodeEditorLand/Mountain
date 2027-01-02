//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::CancelReloadRestart: drop a reload request
//!
//! ## Contract
//!
//! - `Fn()`: delegates to
//!   `Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Cancel_Reload_Restart::Fn("cocoon")`,
//!   dropping a reload's one-shot restart request after the notification
//!   failed.
//!
//! ## Limits
//!
//! - Clears only the one-shot force flag.

/// Drops a reload's one-shot restart request after the notification failed.
pub async fn Fn() {
	Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Cancel_Reload_Restart::Fn("cocoon");
}
