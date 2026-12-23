//! # LibraryMountain::ProcessManagement::CocoonManagement::MonitorCocoonHealthTask: Cocoon health monitor
//!
//! ## Contract
//!
//! - `Fn(state: Arc<Mutex<CocoonProcessState>>)`: loops every
//!   `HealthCheckIntervalSeconds`, calls `CheckOnce`, and exits when the child
//!   is gone (a respawn starts a fresh monitor, so two monitors never observe
//!   the same child).
//! - `CheckOnce(&Arc<Mutex<CocoonProcessState>>, bool) -> bool`: checks `try_wait`;
//!   on exit it records the last exit, clears the child/running/PID/start-time
//!   state, adds a `ProcessCrashed` health issue and schedules a restart with
//!   backoff `1, 2, 4, 8, 16` s up to `MaxRestartAttempts` unless
//!   `RestartSuppressed` is set for a deliberate shutdown/close. A one-shot
//!   `ForceRestart` (reload) bypasses an exhausted budget and resets it. The
//!   budget also resets after `RestartWindowSeconds` without a restart.
//!   Returns `true` while a child is still running and `false` when it exited
//!   or was absent.
//! - Refuses a missing child by logging once and returning `false`; check
//!   errors are logged and recorded as `ProcessCheckError` (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not restart the process itself; it only sends a backoff duration on
//!   `RestartTx` when present. `SpawnRestartHandler` re-checks
//!   `RestartSuppressed` before respawning so a backoff already queued when a
//!   shutdown/close begins is dropped.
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

		if !CheckOnce(&state, false).await {
			return;
		}
	}
}

/// Checks the stored child once. Returns `true` while it is still running and
/// `false` when it exited or no child is stored.
///
/// Shutdown/close/reload callers invoke this directly so exit observation does
/// not wait for the health-monitor tick.
pub(crate) async fn CheckOnce(
	state:&Arc<Mutex<CocoonProcessState>>,

	Quiet:bool,
) -> bool {
	let mut state_guard = state.lock().await;

	// No child process exists - the monitor loop exits; a respawn starts a
	// fresh monitor.
	if state_guard.ChildProcess.is_none() {
		if !Quiet {
			dev_log!(
				"cocoon",
				"[CocoonHealth] No Cocoon process to monitor - exiting \
				 monitor loop"
			);
		}

		return false;
	}

	// Get process ID before checking status.
	let process_id =
		state_guard.ChildProcess.as_ref().map(|c| c.id().unwrap_or(0));

	// Check if process is still running.
	let exit_status = match state_guard.ChildProcess.as_mut() {
		Some(Child) => Child.try_wait(),

		None => return false,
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
				"warn: [CocoonHealth] Cocoon process crashed [PID: {}] \
				 [Exit Code: {}] [Uptime: {}s]",
				process_id.unwrap_or(0),
				exit_code_num,
				uptime
			);

			// Update state
			state_guard.IsRunning = false;

			state_guard.ChildProcess = None;

			state_guard.StartTime = None;

			super::CocoonPID.store(0, std::sync::atomic::Ordering::Relaxed);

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

			let Force = state_guard.ForceRestart;

			let Suppressed = state_guard.RestartSuppressed;

			// A force flag is one-shot whether or not the restart is scheduled.
			state_guard.ForceRestart = false;

			if Suppressed {
				dev_log!(
					"cocoon",
					"[CocoonHealth] Restart suppressed for deliberate \
					 shutdown/close"
				);
			} else {
				// Reset the crash-loop budget after a quiet window.
				if let Some(Last) = state_guard.LastRestartTime {
					if Last.elapsed().as_secs()
						>= super::RestartWindowSeconds
					{
						state_guard.RestartCount = 0;
					}
				}

				// Reload is user-initiated: give it a fresh budget.
				if Force {
					state_guard.RestartCount = 0;
				}

				let RestartCount = state_guard.RestartCount;

				if RestartCount < super::MaxRestartAttempts || Force {
					state_guard.RestartCount += 1;

					state_guard.LastRestartTime =
						Some(tokio::time::Instant::now());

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
						"[CocoonHealth] Scheduling restart attempt {} in {}s",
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
			}

			// This monitor has observed the exit; the respawn starts a fresh
			// monitor. Returning avoids two monitors watching one child after
			// a restart.
			false
		},

		Ok(None) => {
			// Process is still running
			if !Quiet {
				dev_log!(
					"cocoon",
					"[CocoonHealth] Cocoon process is healthy [PID: {}]",
					process_id.unwrap_or(0)
				);
			}

			true
		},

		Err(e) => {
			// Error checking process status
			dev_log!(
				"cocoon",
				"warn: [CocoonHealth] Error checking process status: {}",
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

			true
		},
	}
}
