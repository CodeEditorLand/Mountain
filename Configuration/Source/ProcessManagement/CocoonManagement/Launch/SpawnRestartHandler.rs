//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SpawnRestartHandler: Cocoon restart worker
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>) ->
//!   tokio::sync::mpsc::Sender<u64>`: creates a bounded restart channel and
//!   spawns the `cocoon-restart` thread that respawns Cocoon after each
//!   received backoff delay, and returns the sender the supervisor event sink
//!   forwards `Restart_Scheduled` delays to.
//! - The restart budget, suppression and in-progress guards are owned by
//!   `Hosted::Platform::Process::Supervisor` under `"cocoon"`. After the
//!   backoff sleep the worker calls
//!   `Supervisor::Runtime::Control::Restart::Begin_Restart::Fn("cocoon")`:
//!   `Suppressed` (a deliberate shutdown/close began while sleeping), `Running`
//!   (a manual relaunch already owns a child) and `In_Progress` (another
//!   restart worker is launching) all skip the stale respawn; only `Started`
//!   proceeds.
//! - `MUST` run `LaunchAndManageCocoonSideCar::Fn` inside a current-thread
//!   runtime through `Hosted::Execution::Runtime::Block_On_Owned` because it is
//!   `!Send`.
//! - `MUST` call
//!   `Supervisor::Runtime::Control::Restart::End_Restart::Fn("cocoon", true)`
//!   after a successful restart (resetting the budget) and
//!   `End_Restart("cocoon", false)` on failure (leaving the budget unchanged
//!   and clearing the in-progress guard).
//! - Refuses runtime-build and thread-spawn failures by logging and returning
//!   the sender (mechanism: `Result` matched, `dev_log!`).
//!
//! ## Limits
//!
//! - Does not retry on its own; it restarts only when a backoff delay arrives
//!   on the channel. A skipped suppressed restart is not re-queued; the next
//!   launch installs a fresh channel through the supervisor event sink.
//! - Does not guarantee a restart succeeds; failure is logged and the channel
//!   remains open for later requests.

/// Creates the restart channel and starts the restart thread; returns the
/// sender that schedules backoff delays.
pub(crate) async fn Fn(
	ApplicationHandle: &tauri::AppHandle,

	Environment: &Arc<MountainEnvironment>,
) -> tokio::sync::mpsc::Sender<u64> {
	let (RestartTx, mut RestartRx) = tokio::sync::mpsc::channel::<u64>(1);

	let RestartAppHandle = ApplicationHandle.clone();

	let RestartEnvironment = Environment.clone();

	// `LaunchAndManageCocoonSideCar` is `!Send` (parking_lot guards held
	// across .await). We give it a dedicated current-thread runtime driven
	// through `Hosted::Execution::Runtime::Block_On_Owned`, so no cross-thread
	// move is required. `RestartRx`, `AppHandle`, and
	// `Arc<MountainEnvironment>` are all `Send`, so they cross the thread
	// boundary without issue.
	match Hosted::Execution::Spawn::Thread("cocoon-restart", 0, move || {
		let Ok(rt) = Hosted::Execution::Runtime::Current_Thread() else {
			dev_log!("cocoon", "error: [CocoonRestart] runtime build failed");

			return;
		};

		Hosted::Execution::Runtime::Block_On_Owned(&rt, async move {
			while let Some(BackoffSecs) = RestartRx.recv().await {
				tokio::time::sleep(tokio::time::Duration::from_secs(
					BackoffSecs,
				))
				.await;

				dev_log!(
					"cocoon",
					"[CocoonRestart] Restarting Cocoon after {}s \
						 backoff...",
					BackoffSecs
				);

				// A deliberate shutdown/close may have started while this
				// backoff was sleeping, a manual relaunch may already own
				// a fresh child, or another restart worker may be
				// launching. The supervisor's persistent per-name state
				// answers all three atomically so a stale backoff cannot
				// spawn a second Cocoon on the same port.
				match Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Begin_Restart::Fn(
						"cocoon",
					) {
						Hosted::Platform::Process::Supervisor::Restart_Begin::Suppressed => {
							dev_log!(
								"cocoon",

								"[CocoonRestart] Restart suppressed by \
								 shutdown/close; skipping respawn"
							);

							continue;
						},

						Hosted::Platform::Process::Supervisor::Restart_Begin::Running => {
							dev_log!(
								"cocoon",

								"[CocoonRestart] A Cocoon child is already \
								 running; skipping stale restart"
							);

							continue;
						},

						Hosted::Platform::Process::Supervisor::Restart_Begin::In_Progress => {
							dev_log!(
								"cocoon",

								"[CocoonRestart] Another restart is already \
								 launching; skipping stale restart"
							);

							continue;
						},

						Hosted::Platform::Process::Supervisor::Restart_Begin::Started => {},
					}

				match super::LaunchAndManageCocoonSideCar::Fn(
					RestartAppHandle.clone(),
					RestartEnvironment.clone(),
				)
				.await
				{
					Ok(()) => {
						dev_log!(
							"cocoon",
							"[CocoonRestart] Cocoon restarted successfully"
						);

						Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::End_Restart::Fn(
							"cocoon", true,
						);
					},

					Err(Error) => {
						dev_log!(
							"cocoon",
							"error: [CocoonRestart] Restart failed: {}",
							Error
						);

						Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::End_Restart::Fn(
							"cocoon", false,
						);
					},
				}
			}
		});
	}) {
		Err(Error) => {
			dev_log!(
				"cocoon",
				"error: [CocoonRestart] thread spawn failed: {}",
				Error
			);
		},

		Ok(_) => {},
	}

	RestartTx
}

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
