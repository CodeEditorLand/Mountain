//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::HardKillCocoonImpl: force-terminate Cocoon
//!
//! ## Contract
//!
//! - `Fn()`: releases the `"cocoon"` process lease retained by
//!   `Hosted::Platform::Process::Registry` (closing the Windows kill-on-close
//!   Job Object terminates node and every descendant in the job), takes the
//!   stored child handle and, when still alive, terminates the whole process
//!   tree through `Hosted::Platform::Process::Terminate_Tree` as the fallback
//!   for a lease that could not be attached, sends the direct-child kill
//!   (`start_kill`), waits up to 2 s, clears the mirrored `CocoonPID` and sets
//!   `IsRunning = false`.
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
//! - `MUST` still release the lease when the direct child already exited so
//!   descendants left in the job are terminated by the job close.
//!
//! ## Limits
//!
//! - Does not clear `StartTime`, `RestartCount`, `LastRestartTime` or
//!   `RestartTx`.
//! - Does not guarantee the OS has reaped the direct child if the 2 s wait
//!   expires; the job close/process termination is still issued.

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

			// Release the owned lease first: on Windows closing the retained
			// job handle kills node and every descendant still associated with
			// the job; on Unix the lease terminates the sidecar's process
			// group. The release is PID-scoped so a late hard kill cannot drop
			// a newer lease for the same name. A `false` result means no lease
			// was attached (or it was already released), so the tree helper
			// below is the fallback.
			let Lease_Released = PID != 0
				&& Hosted::Platform::Process::Registry::Release_PID(
					"cocoon", PID,
				);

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

					if !Lease_Released {
						let _ = Hosted::Platform::Process::Terminate_Tree(
							PID,
							std::time::Duration::from_millis(500),
						);
					}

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

					if !Lease_Released {
						let _ = Hosted::Platform::Process::Terminate_Tree(
							PID,
							std::time::Duration::from_millis(500),
						);
					}
				},
			}
		},

		None => {},
	}

	super::super::super::State::CocoonPID::Const
		.store(0, std::sync::atomic::Ordering::Relaxed);

	State.IsRunning = false;
}

use crate::dev_log;
