//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::HardKillCocoonImpl: force-terminate Cocoon
//!
//! ## Contract
//!
//! - `Fn()`: takes the stored child handle; if still alive sends SIGKILL
//!   (`start_kill`) and waits up to 2 s, then sets `IsRunning = false`.
//! - Clears the extension file-system provider registry
//!   (`Environment::FileSystemProvider::Registry::Lookup::Clear::Fn`): the
//!   killed host owned every registered provider, so later provider calls fail
//!   as unsupported instead of reaching a dead sidecar.
//! - Clears the reserved subscription registry
//!   (`Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn`):
//!   the killed host owned every recorded listener handle, and the registry is
//!   bookkeeping only (delivery is out-of-band).
//! - Clears the shared extension-storage watch registry
//!   (`Environment::Transport::StorageProvider::WatchExtensionStorage::Clear`)
//!   and the extension sync-key registry
//!   (`Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn`): the
//!   killed host owned every watched extension id and every registered sync
//!   key, so a later session cannot inherit them.
//! - Refuses no stored child as a no-op (mechanism: `match` on `take()`);
//!   kill/wait failures are logged (mechanism: `dev_log!`).
//!
//! ## Limits
//!
//! - Does not clear `StartTime`, `RestartCount`, `LastRestartTime` or
//!   `RestartTx`.
//! - Does not guarantee the OS has reaped the child if the 2 s wait expires.
//! - Does not clear the mirrored `CocoonPID`.

/// Force-terminates the stored Cocoon child and marks it not running.
pub(crate) async fn Fn() {
	// The extension host that owned every registered file-system provider is
	// gone; drop its scheme entries so later calls fail as unsupported rather
	// than reaching a dead sidecar.
	crate::Environment::FileSystemProvider::Registry::Lookup::Clear::Fn();

	// The extension host that owned every recorded listener handle is gone;
	// drop the reserved subscription bookkeeping as well.
	crate::Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn(
	);

	// The extension host that owned every watched shared-storage extension and
	// every registered sync key is gone; drop those session-scoped records so
	// the next host cannot inherit them.
	crate::Environment::Transport::StorageProvider::WatchExtensionStorage::Clear();

	crate::Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn();

	let mut State = super::super::super::State::CocoonState::Const.lock().await;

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

use crate::dev_log;
