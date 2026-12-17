//! # Mountain::ProcessManagement::CocoonManagement::SpawnRestartHandler
//!
//! ## What this is
//!
//! Wires the automatic-restart channel: a dedicated `cocoon-restart` thread
//! runs a current-thread runtime + `LocalSet` (because
//! `LaunchAndManageCocoonSideCar` is `!Send`), sleeps the backoff duration sent
//! by the health monitor, clears the state and respawns Cocoon, resetting
//! `RestartCount` on success.
//!
//! ## What it refuses
//!
//! - Runtime build or thread spawn failures: logged; restart failures: logged
//!   with the counter kept.

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub(crate) async fn Fn(
	ApplicationHandle:&tauri::AppHandle,

	Environment:&Arc<MountainEnvironment>,
) {
	let (RestartTx, mut RestartRx) = tokio::sync::mpsc::channel::<u64>(1);

	super::COCOON_STATE.lock().await.RestartTx = Some(RestartTx);

	let RestartAppHandle = ApplicationHandle.clone();

	let RestartEnvironment = Environment.clone();

	let RestartState = Arc::clone(&super::COCOON_STATE);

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
