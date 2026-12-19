//! # Mountain::ProcessManagement::CocoonManagement::SpawnRestartHandler: Cocoon restart worker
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
//! - Refuses runtime-build and thread-spawn failures by logging and returning
//!   (mechanism: `Result` matched, `dev_log!`).
//!
//! ## Limits
//!
//! - Does not retry on its own; it restarts only when a backoff delay arrives
//!   on the channel.
//! - Does not guarantee a restart succeeds; failure is logged and the channel
//!   remains open for later requests.

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Installs the restart sender in `CocoonState` and starts the restart thread.
pub(crate) async fn Fn(
	ApplicationHandle:&tauri::AppHandle,

	Environment:&Arc<MountainEnvironment>,
) {
	let (RestartTx, mut RestartRx) = tokio::sync::mpsc::channel::<u64>(1);

	super::CocoonState.lock().await.RestartTx = Some(RestartTx);

	let RestartAppHandle = ApplicationHandle.clone();

	let RestartEnvironment = Environment.clone();

	let RestartState = Arc::clone(&super::CocoonState);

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

			let local = tokio::task::LocalSet::new();

			local.block_on(&rt, async move {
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

							RestartState.lock().await.RestartCount = 0;
						},

						Err(Error) => {
							dev_log!(
								"cocoon",
								"error: [CocoonRestart] Restart failed: {}",
								Error
							);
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
