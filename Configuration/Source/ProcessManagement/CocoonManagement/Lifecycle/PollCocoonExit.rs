//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::PollCocoonExit: poll the stored child
//!
//! ## Contract
//!
//! - `Fn() -> bool`: checks the stored Cocoon child once so shutdown/close/
//!   reload can observe an exit immediately instead of waiting for the health
//!   monitor tick. Returns `true` while a child is still running.
//!
//! ## Limits
//!
//! - Quiet check: no health log line when the child is absent or running.

/// Checks the stored Cocoon child once so shutdown/close/reload can observe an
/// exit immediately instead of waiting for the health monitor tick. Returns
/// `true` while a child is still running.
pub async fn Fn() -> bool {

	super::super::super::Health::MonitorCocoonHealthTask::CheckOnce::Fn(
		&*super::super::super::State::CocoonState::Const,

		true,
	)
	.await
}
