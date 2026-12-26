//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SpawnRestartHandler: Cocoon restart worker
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>)`: installs a restart channel in
//!   `CocoonState.RestartTx` and spawns the `cocoon-restart` thread that
//!   respawns Cocoon after each received backoff delay.
//! - `MUST` run `LaunchAndManageCocoonSideCar::Fn` inside a current-thread
//!   runtime with a `LocalSet` because it is `!Send`.
//! - `MUST` reset `RestartCount` to 0 after a successful restart and leave it
//!   unchanged when the restart fails.
//! - `MUST` re-check `RestartSuppressed` after the backoff sleep and skip the
//!   respawn when a deliberate shutdown/close has begun, so a restart already
//!   queued by the health monitor cannot race shutdown.
//! - `MUST` skip a stale backoff when `ChildProcess` is already `Some`, so a
//!   manual relaunch and a queued monitor restart never spawn two Cocoons on
//!   the same port.
//! - `MUST` set `RestartInProgress` while launching and clear it after the
//!   launch settles (or when the launch stores its child), so two stale
//!   backoffs cannot launch concurrently.
//! - Refuses runtime-build and thread-spawn failures by logging and returning
//!   (mechanism: `Result` matched, `dev_log!`).
//!
//! ## Limits
//!
//! - Does not retry on its own; it restarts only when a backoff delay arrives
//!   on the channel. A skipped suppressed restart is not re-queued; the next
//!   launch installs a fresh channel.
//! - Does not guarantee a restart succeeds; failure is logged and the channel
//!   remains open for later requests.

/// Installs the restart sender in `CocoonState` and starts the restart thread.
pub(crate) async fn Fn(
	ApplicationHandle:&tauri::AppHandle,

	Environment:&Arc<MountainEnvironment>,
) {

	let (RestartTx, mut RestartRx) = tokio::sync::mpsc::channel::<u64>(1);

	super::super::State::CocoonState::Const.lock().await.RestartTx =
		Some(RestartTx);

	let RestartAppHandle = ApplicationHandle.clone();

	let RestartEnvironment = Environment.clone();

	let RestartState = Arc::clone(&super::super::State::CocoonState::Const);

	// `LaunchAndManageCocoonSideCar` is `!Send` (parking_lot guards held
	// across .await). We give it a dedicated current-thread runtime
	// wrapped in a `LocalSet` so `spawn_local` works and no cross-thread
	// move is required. `RestartRx`, `AppHandle`, and
	// `Arc<MountainEnvironment>` are all `Send`, so they cross the thread
	// boundary without issue.
	match std::thread::Builder::new().name("cocoon-restart".into()).spawn(
		move || {
			let Ok(rt) = tokio::runtime::Builder::new_current_thread()
				.enable_all()
				.build()

			else {
				dev_log!(
					"cocoon",

					"error: [CocoonRestart] runtime build failed"
				);

				return;
			};

			tokio::task::LocalSet::new().block_on(&rt, async move {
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
					// backoff was sleeping. Re-check the suppression flag so a
					// queued restart cannot respawn Cocoon after shutdown.
					{
						let mut Guard = RestartState.lock().await;

						if Guard.RestartSuppressed {
							dev_log!(
								"cocoon",

								"[CocoonRestart] Restart suppressed by \
								 shutdown/close; skipping respawn"
							);

							continue;
						}

						// A manual relaunch (starter kill / reload / earlier
						// restart) may already own a fresh child by the time
						// this stale backoff wakes up. Never spawn a second
						// Cocoon on the same port.
						if Guard.ChildProcess.is_some() {
							dev_log!(
								"cocoon",

								"[CocoonRestart] A Cocoon child is already \
								 running; skipping stale restart"
							);

							continue;
						}

						if Guard.RestartInProgress {
							dev_log!(
								"cocoon",

								"[CocoonRestart] Another restart is already \
								 launching; skipping stale restart"
							);

							continue;
						}

						Guard.RestartInProgress = true;
					}

					{
						let mut Guard = RestartState.lock().await;

						Guard.IsRunning = false;

						Guard.ChildProcess = None;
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

							let mut Guard = RestartState.lock().await;

							Guard.RestartCount = 0;

							Guard.RestartInProgress = false;
						},

						Err(Error) => {
							dev_log!(
								"cocoon",

								"error: [CocoonRestart] Restart failed: {}",

								Error
							);

							RestartState.lock().await.RestartInProgress = false;
						},
					}
				}
			});
		},
	) {
		Err(Error) => {
			dev_log!(
				"cocoon",

				"error: [CocoonRestart] thread spawn failed: {}",

				Error
			);
		},

		Ok(_) => {},
	}
}

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
