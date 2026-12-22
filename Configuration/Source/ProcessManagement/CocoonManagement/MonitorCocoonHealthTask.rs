//! # LibraryMountain::ProcessManagement::CocoonManagement::MonitorCocoonHealthTask: Cocoon health monitor
//!
//! ## Contract
//!
//! - `Fn(state: Arc<Mutex<CocoonProcessState>>)`: loops every
//!   `HealthCheckIntervalSeconds` and checks `try_wait`; on exit it records the
//!   last exit, clears the child/running/PID state, adds a `ProcessCrashed`
//!   health issue and schedules a restart with backoff `1, 2, 4, 8, 16` s up to
//!   5 attempts.
//! - Refuses a missing child by logging once and returning (mechanism: `else` /
//!   `return`); check errors are logged and recorded as `ProcessCheckError`
//!   (mechanism: `match`); no restart is scheduled after 5 attempts (mechanism:
//!   `RestartCount < 5` guard).
//!
//! ## Limits
//!
//! - Does not restart the process itself; it only sends a backoff duration on
//!   `RestartTx` when present.
//! - Does not clear `StartTime` or `LastRestartTime` on crash.
//! - Does not verify health beyond `try_wait` (no RPC ping).

use std::{sync::Arc, time::Duration};

use tokio::sync::Mutex;

use crate::{
	IPC::Common::HealthStatus::HealthIssue::Enum as HealthIssue,
	ProcessManagement::CocoonManagement::CocoonProcessState::CocoonProcessState,
	dev_log,
};

/// Monitors the Cocoon child until it exits or the handle is absent, recording
/// crashes and scheduling restarts.
pub(crate) async fn Fn(state:Arc<Mutex<CocoonProcessState>>) {

	loop {
		tokio::time::sleep(Duration::from_secs(
			super::HealthCheckIntervalSeconds,
		))
		.await;

		let mut state_guard = state.lock().await;

		// Check if we have a child process to monitor
		if state_guard.ChildProcess.is_some() {
			// Get process ID before checking status
			let process_id =
				state_guard.ChildProcess.as_ref().map(|c| c.id().unwrap_or(0));

			// Check if process is still running
			let exit_status = match state_guard.ChildProcess.as_mut() {
				Some(Child) => Child.try_wait(),

				None => continue,
			};

			match exit_status {
				Ok(Some(exit_code)) => {
					// Process has exited (crashed or terminated)
					let uptime = state_guard
						.StartTime
						.map(|t| t.elapsed().as_secs())
						.unwrap_or(0);

					let exit_code_num = exit_code.code().unwrap_or(-1);

					super::Record_Exit(exit_code.code(), None);

					dev_log!(
						"cocoon",

						"warn: [CocoonHealth] Cocoon process crashed [PID: \
						 {}] [Exit Code: {}] [Uptime: {}s]",
						process_id.unwrap_or(0),

						exit_code_num,

						uptime
					);

					// Update state
					state_guard.IsRunning = false;

					state_guard.ChildProcess = None;

					super::CocoonPID
						.store(0, std::sync::atomic::Ordering::Relaxed);

					// Report health issue
					{
						let mut health = super::CocoonHealth.lock().await;

						health.AddIssue(HealthIssue::Custom(format!(
							"ProcessCrashed (Exit code: {})",

							exit_code_num
						)));

						dev_log!(
							"cocoon",

							"warn: [CocoonHealth] Health score: {}",

							health.HealthScore
						);
					}

					// Schedule an automatic restart with exponential backoff.
					let RestartCount = state_guard.RestartCount;

					if RestartCount < 5 {
						state_guard.RestartCount += 1;

						// Backoff: 1, 2, 4, 8, 16 seconds.
						let BackoffSecs = 1u64 << RestartCount.min(4);

						match state_guard.RestartTx {
							Some(ref Tx) => {
								let _ = Tx.try_send(BackoffSecs);
							},

							None => {},
						}

						dev_log!(
							"cocoon",

							"[CocoonHealth] Scheduling restart attempt {} in \
							 {}s",
							RestartCount + 1,

							BackoffSecs
						);
					} else {
						dev_log!(
							"cocoon",

							"error: [CocoonHealth] Max restarts ({}) reached; \
							 not restarting",
							state_guard.RestartCount
						);
					}
				},

				Ok(None) => {
					// Process is still running
					dev_log!(
						"cocoon",

						"[CocoonHealth] Cocoon process is healthy [PID: {}]",

						process_id.unwrap_or(0)
					);
				},

				Err(e) => {
					// Error checking process status
					dev_log!(
						"cocoon",

						"warn: [CocoonHealth] Error checking process status: \
						 {}",
						e
					);

					// Report health issue
					{
						let mut health = super::CocoonHealth.lock().await;

						health.AddIssue(HealthIssue::Custom(format!(
							"ProcessCheckError: {}",

							e
						)));
					}
				},
			}
		} else {
			// No child process exists - log once and exit the monitor loop; a
			// respawn starts a fresh monitor.
			dev_log!(
				"cocoon",

				"[CocoonHealth] No Cocoon process to monitor - exiting \
				 monitor loop"
			);

			drop(state_guard);

			return;
		}
	}
}
