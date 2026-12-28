//! # LibraryMountain::RunTime::Shutdown::PersistMementos: serialized memento snapshot persistence
//!
//! ## Contract
//!
//! - `Fn(&ApplicationState)`: flushes every live `Hosted::Persistence` store
//!   through `MementoStore::Flush_All` (including the StorageProvider's queued
//!   debounced snapshots), then persists the current global memento snapshot
//!   through `MementoStore::Save` when `GlobalMementoPath` is non-empty and the
//!   current workspace memento snapshot when `WorkSpaceMementoPath` is `Some`
//!   and non-empty. Both path locks are read at call time, so later path
//!   changes are honoured; no lock is held across an `.await`.
//! - Ordering is owned by `Hosted::Persistence::Store`: every write for one
//!   path is serialized by the shared store's gate and carries a monotonic
//!   generation, so a late debounced timer snapshot older than the final save
//!   is skipped instead of overwriting it.
//! - Save failures are logged and never propagated: the flush hook's
//!   `FlushMemento` contract has a `()` output.
//!
//! ## Limits
//!
//! - Writes are not fsynced (`Hosted::File::WriteAtomic` does not fsync).
//! - `Flush_All` flushes every live store; stores with no queued snapshot are
//!   no-ops.
//! - Does not hydrate, clear or mutate the in-memory snapshots.

/// Persists the current global and workspace memento snapshots to their
/// configured paths after flushing pending debounced storage writes.
pub async fn Fn(AppState:&ApplicationState) {

	MementoStore::Flush_All();

	let GlobalPath = AppState.GlobalMementoPath.lock().clone();

	if !GlobalPath.as_os_str().is_empty() {
		M!(MementoStore::Save(
			&GlobalPath,

			&AppState.Configuration.GetGlobalMemento(),
		)
		|> Best_Effort(|Error| dev_log!(
			"storage",

			"error: [MementoFlush] Failed to persist global memento to '{}': \
			 {}",
			GlobalPath.display(),

			Error
		)));
	}

	let WorkSpacePath = AppState.WorkSpaceMementoPath.lock().clone();

	if let Some(WorkSpacePath) =
		WorkSpacePath.filter(|Path| !Path.as_os_str().is_empty())

	{
		M!(MementoStore::Save(
			&WorkSpacePath,

			&AppState.Configuration.GetWorkSpaceMemento(),
		)
		|> Best_Effort(|Error| dev_log!(
			"storage",

			"error: [MementoFlush] Failed to persist workspace memento to \
			 '{}': {}",
			WorkSpacePath.display(),

			Error
		)));
	}
}

use crate::{
	ApplicationState::{
		Internal::Persistence::MementoStore,
		State::ApplicationState::Struct as ApplicationState,
	},
	dev_log,
};
