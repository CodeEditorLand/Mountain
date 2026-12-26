//! # LibraryMountain::RunTime::Shutdown::SaveApplicationState: state persistence
//!
//! ## Contract
//!
//! - `SaveApplicationState() -> Result<(), Error_Common::Enum>`: reads the
//!   global memento and its path, then persists them through
//!   `MementoSaver::Fn`; when `WorkSpaceMementoPath` is `Some` and non-empty it
//!   also reads the workspace memento snapshot and persists it through
//!   `MementoSaver::Fn` to that path. Both storage debouncers are flushed
//!   through `Environment::StorageProvider::Debouncer::FlushAllPendingWrites::Fn`
//!   first so a workspace debounce window is not lost on exit.
//! - Serializes with the boot memento flush hook through
//!   `PersistMementos::Lock` so a hook save and the shutdown save cannot race
//!   on the shared `.json.tmp` path. The lock is released before returning.
//!   `PersistMementos::Fn` is not called from here because it acquires the same
//!   lock; the workspace save is issued directly under this guard.
//! - Under `ReactorMementos` `GetGlobalMemento` / `GetWorkSpaceMemento` are
//!   lock-free reads of the scope reactors' latest immutable snapshots; the
//!   saved bytes are identical to the default mode.
//! - `MUST` write a sibling `json.tmp` file and rename it over the target so a
//!   crash mid-write leaves the previous memento intact (mechanism:
//!   `MementoSaver::Fn`).
//! - Refuses directory, serialisation, write or rename failures with
//!   `FileSystemIO` or `SerializationError` (mechanism: `Result` propagated
//!   from `MementoSaver::Fn`). A global failure returns before the workspace
//!   save, preserving the global-first behaviour; a workspace failure after a
//!   successful global save is returned the same way.
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or directory: `MementoSaver` does not,
//!   so durability across power loss is not guaranteed.
//! - Does not validate the memento path or contents beyond what `MementoSaver`
//!   checks.
//! - Saves nothing for the workspace scope when `WorkSpaceMementoPath` is
//!   `None` or empty (no workspace entered).

impl ApplicationRunTime {
	/// Saves application state atomically through `MementoSaver`.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::FileSystemIO` or `SerializationError` from
	/// `MementoSaver::Fn` when the directory, write, rename or serialisation
	/// fails for the global or workspace memento.
	pub async fn SaveApplicationState(&self) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Saving application state..."
		);

		let _Guard = PersistMementos::Lock().await;

		crate::Environment::StorageProvider::Debouncer::FlushAllPendingWrites::Fn().await;

		let AppState = &self.Environment.ApplicationState;

		let GlobalMemento = AppState.Configuration.GetGlobalMemento();

		let GlobalMementoPath = AppState.GlobalMementoPath.lock().clone();

		MementoSaver::Fn(&GlobalMementoPath, &GlobalMemento).await?;

		// Workspace memento is optional: only an entered workspace publishes
		// `WorkSpaceMementoPath` (`MementoWorkSpace::Fn`). Saved directly
		// under the guard already held here; `PersistMementos::Fn` would
		// re-acquire the same lock and deadlock.
		let WorkSpaceMementoPath = AppState.WorkSpaceMementoPath.lock().clone();

		if let Some(WorkSpaceMementoPath) =
			WorkSpaceMementoPath.filter(|Path| !Path.as_os_str().is_empty())
		{
			let WorkSpaceMemento = AppState.Configuration.GetWorkSpaceMemento();

			MementoSaver::Fn(&WorkSpaceMementoPath, &WorkSpaceMemento).await?;
		}

		Ok(())
	}
}

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::Internal::Persistence::MementoSaver,
	RunTime::{
		ApplicationRunTime::Struct as ApplicationRunTime,
		Shutdown::PersistMementos,
	},
	dev_log,
};
