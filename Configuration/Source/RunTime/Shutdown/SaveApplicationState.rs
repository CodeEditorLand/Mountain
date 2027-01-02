//! # LibraryMountain::RunTime::Shutdown::SaveApplicationState: state persistence
//!
//! ## Contract
//!
//! - `SaveApplicationState() -> Result<(), Error_Common::Enum>`: reads the
//!   global memento and its path, then persists them through
//!   `MementoStore::Save`; when `WorkSpaceMementoPath` is `Some` and non-empty
//!   it also reads the workspace memento snapshot and persists it through
//!   `MementoStore::Save` to that path. Every live persistence store is flushed
//!   through `MementoStore::Flush_All` first so queued StorageProvider debounce
//!   windows are not lost on exit.
//! - Ordering is owned by `Hosted::Persistence::Store`: both the boot flush
//!   hook and this shutdown path write through the same shared per-path store,
//!   whose write gate serializes them and whose monotonic generation makes a
//!   late older debounced snapshot skip instead of overwriting a newer save.
//! - Under `ReactorMementos` `GetGlobalMemento` / `GetWorkSpaceMemento` are
//!   lock-free reads of the scope reactors' latest immutable snapshots; the
//!   saved bytes are identical to the default mode.
//! - `MUST` write through `Hosted::File::Writes::WriteAtomic` (unique sibling temporary
//!   and rename) so a crash mid-write leaves the previous memento intact
//!   (mechanism: `Hosted::Persistence::Store::Save`).
//! - Refuses directory, serialisation, write or rename failures with
//!   `FileSystemIO` or `SerializationError` (mechanism: `Result` propagated
//!   from `MementoStore::Save`). A global failure returns before the workspace
//!   save, preserving the global-first behaviour; a workspace failure after a
//!   successful global save is returned the same way.
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or directory:
//!   `Hosted::File::Writes::WriteAtomic` does not, so durability across power loss is
//!   not guaranteed.
//! - Does not validate the memento path or contents beyond what the persistence
//!   owner checks.
//! - Saves nothing for the workspace scope when `WorkSpaceMementoPath` is
//!   `None` or empty (no workspace entered).

impl ApplicationRunTime {
	/// Saves application state atomically through `MementoStore`.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::FileSystemIO` or `SerializationError` from
	/// `MementoStore::Save` when the directory, write, rename or serialisation
	/// fails for the global or workspace memento.
	pub async fn SaveApplicationState(
		&self,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Saving application state..."
		);

		MementoStore::Flush_All();

		let AppState = &self.Environment.ApplicationState;

		let GlobalMemento = AppState.Configuration.GetGlobalMemento();

		MementoStore::Save(
			&AppState.GlobalMementoPath.lock().clone(),
			&GlobalMemento,
		)?;

		// Workspace memento is optional: only an entered workspace publishes
		// `WorkSpaceMementoPath` (`MementoWorkSpace::Fn`).
		let WorkSpaceMementoPath = AppState.WorkSpaceMementoPath.lock().clone();

		if let Some(WorkSpaceMementoPath) =
			WorkSpaceMementoPath.filter(|Path| !Path.as_os_str().is_empty())
		{
			MementoStore::Save(
				&WorkSpaceMementoPath,
				&AppState.Configuration.GetWorkSpaceMemento(),
			)?;
		}

		Ok(())
	}
}

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::Internal::Persistence::MementoStore,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
