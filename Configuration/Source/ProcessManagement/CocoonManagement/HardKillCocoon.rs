//! # Mountain::ProcessManagement::CocoonManagement::HardKillCocoon
//!
//! ## What this is
//!
//! Force-terminates the stored Cocoon child after the graceful `$shutdown`
//! attempt: clears the handle, sends `start_kill` (SIGKILL) if still alive with
//! a 2 s best-effort wait, and sets `IsRunning = false`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: no stored child is a no-op; kill/wait failures are
//!   logged.

use crate::dev_log;

pub(crate) async fn Fn() {
	let mut State = super::COCOON_STATE.lock().await;

	match State.ChildProcess.take() {
		Some(mut Child) => {
			let PID = Child.id().unwrap_or(0);

			match Child.try_wait() {
				Ok(Some(_Status)) => {
					dev_log!(
						"cocoon",
						"[CocoonShutdown] Child PID {} already exited; \
						 clearing handle.",
						PID
					);
				},

				Ok(None) => {
					dev_log!(
						"cocoon",
						"[CocoonShutdown] Child PID {} still alive after \
						 $shutdown; sending SIGKILL.",
						PID
					);

					match Child.start_kill() {
						Err(Error) => {
							dev_log!(
								"cocoon",
								"warn: [CocoonShutdown] start_kill failed on \
								 PID {}: {}",
								PID,
								Error
							);
						},

						Ok(_) => {},
					}

					// Best-effort wait so the OS reaps and frees the port.
					let _ = tokio::time::timeout(
						std::time::Duration::from_secs(2),
						Child.wait(),
					)
					.await;
				},

				Err(Error) => {
					dev_log!(
						"cocoon",
						"warn: [CocoonShutdown] try_wait failed on PID {}: {}",
						PID,
						Error
					);
				},
			}
		},

		None => {},
	}

	State.IsRunning = false;
}
