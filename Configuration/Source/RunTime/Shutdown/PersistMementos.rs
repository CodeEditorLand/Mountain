//! # LibraryMountain::RunTime::Shutdown::PersistMementos: serialized memento snapshot persistence
//!
//! ## Contract
//!
//! - `Lock() -> MutexGuard<'static, ()>`: acquires the process-wide
//!   `tokio::sync::Mutex` that serializes `MementoSaver::Fn` writes from the
//!   boot memento flush hook and the shutdown `SaveApplicationState` path, so
//!   concurrent saves cannot collide on the sibling `.json.tmp` file.
//! - `Fn(&ApplicationState)`: flushes both StorageProvider debouncers through
//!   `FlushAllPendingWrites::Fn`, then persists the current global memento
//!   snapshot through `MementoSaver::Fn` when `GlobalMementoPath` is non-empty
//!   and the current workspace memento snapshot when `WorkSpaceMementoPath` is
//!   `Some` and non-empty. Both path locks are read at call time, so later path
//!   changes are honoured; no lock is held across an `.await`.
//! - Save failures are logged and never propagated: the flush hook's
//!   `FlushMemento` contract has a `()` output.
//!
//! ## Limits
//!
//! - Writes are not fsynced (same as `MementoSaver::Fn`).
//! - Serializes hook saves and the hook's debouncer flush only; a debouncer
//!   timer task that already dequeued its snapshot can still write concurrently
//!   with the final memento save.
//! - Does not hydrate, clear or mutate the in-memory snapshots.

/// Acquires the process-wide memento persistence lock.
pub async fn Lock() -> tokio::sync::MutexGuard<'static, ()> {
	static PersistenceMutex:OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

	PersistenceMutex.get_or_init(|| tokio::sync::Mutex::new(())).lock().await
}

/// Persists the current global and workspace memento snapshots to their
/// configured paths after flushing pending debounced storage writes.
pub async fn Fn(AppState:&ApplicationState) {
	let _Guard = Lock().await;

	crate::Environment::Transport::StorageProvider::Debouncer::FlushAllPendingWrites::Fn()
		.await;

	let GlobalPath = AppState.GlobalMementoPath.lock().clone();

	if !GlobalPath.as_os_str().is_empty() {
		let Snapshot = AppState.Configuration.GetGlobalMemento();

		if let Err(Error) = MementoSaver::Fn(&GlobalPath, &Snapshot).await {
			dev_log!(
				"storage",
				"error: [MementoFlush] Failed to persist global memento to \
				 '{}': {}",
				GlobalPath.display(),
				Error
			);
		}
	}

	let WorkSpacePath = AppState.WorkSpaceMementoPath.lock().clone();

	if let Some(WorkSpacePath) =
		WorkSpacePath.filter(|Path| !Path.as_os_str().is_empty())
	{
		let Snapshot = AppState.Configuration.GetWorkSpaceMemento();

		if let Err(Error) = MementoSaver::Fn(&WorkSpacePath, &Snapshot).await {
			dev_log!(
				"storage",
				"error: [MementoFlush] Failed to persist workspace memento to \
				 '{}': {}",
				WorkSpacePath.display(),
				Error
			);
		}
	}
}

use std::sync::OnceLock;

use crate::{
	ApplicationState::{
		Internal::Persistence::MementoSaver,
		State::ApplicationState::Struct as ApplicationState,
	},
	dev_log,
};
