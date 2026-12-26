//! # LibraryMountain::ProcessManagement::CocoonManagement::Health::MonitorCocoonHealthTask::Fn: health monitor loop
//!
//! ## Contract
//!
//! - `Fn(state: Arc<Mutex<CocoonProcessState::Struct>>)`: loops every
//!   `Contract::HealthCheckIntervalSeconds::Const`, calls `CheckOnce::Fn`, and
//!   exits when the child is gone (a respawn starts a fresh monitor, so two
//!   monitors never observe the same child).
//!
//! ## Limits
//!
//! - Does not restart the process itself; the check sends a backoff duration on
//!   `RestartTx` when present.

/// Monitors the Cocoon child until it exits or the handle is absent, recording
/// crashes and scheduling restarts.
pub(crate) async fn Fn(state:Arc<Mutex<CocoonProcessState>>) {

	loop {
		tokio::time::sleep(Duration::from_secs(
			HealthCheckIntervalSeconds::Const,
		))
		.await;

		if !CheckOnce::Fn(&state, false).await {
			return;
		}
	}
}

use std::{sync::Arc, time::Duration};

use tokio::sync::Mutex;

use crate::ProcessManagement::CocoonManagement::{
	Contract::HealthCheckIntervalSeconds,
	State::CocoonProcessState::Struct as CocoonProcessState,
};

use super::CheckOnce;
