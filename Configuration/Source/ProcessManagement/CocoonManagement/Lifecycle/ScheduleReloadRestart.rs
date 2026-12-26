//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::ScheduleReloadRestart: queue a reload respawn
//!
//! ## Contract
//!
//! - `Fn()`: queues a reload respawn after a timeout hard-kill.
//!   `HardKillCocoon` takes the child handle without recording an exit, so the
//!   monitor never observes it; this sends the backoff directly to the restart
//!   worker instead.
//!
//! ## Limits
//!
//! - Best-effort send on `RestartTx`; does not wait for the respawn.

/// Queues a reload respawn after a timeout hard-kill. `HardKillCocoon` takes
/// the child handle without recording an exit, so the monitor never observes
/// it; this sends the backoff directly to the restart worker instead.
pub async fn Fn() {

	let mut state = super::super::super::State::CocoonState::Const.lock().await;

	state.RestartSuppressed = false;

	state.ForceRestart = false;

	state.RestartCount = state.RestartCount.saturating_add(1);

	state.LastRestartTime = Some(tokio::time::Instant::now());

	if let Some(Tx) = state.RestartTx.as_ref() {
		let _ = Tx.try_send(1);
	}
}
