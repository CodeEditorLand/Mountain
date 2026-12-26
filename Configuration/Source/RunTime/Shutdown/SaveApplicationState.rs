//! # LibraryMountain::RunTime::Shutdown::SaveApplicationState: state persistence
//!
//! ## Contract
//!
//! - `SaveApplicationState() -> Result<(), Error_Common::Enum>`: reads the
//!   global memento and its path, then persists them through
//!   `MementoSaver::Fn`; flushes both storage debouncers through
//!   `Environment::StorageProvider::Debouncer::FlushAllPendingWrites::Fn` first
//!   so a workspace debounce window is not lost on exit.
//! - Under `ReactorMementos` `GetGlobalMemento` is a lock-free read of the
//!   global memento reactor's latest immutable snapshot; the saved bytes are
//!   identical to the default mode.
//! - `MUST` write a sibling `json.tmp` file and rename it over the target so a
//!   crash mid-write leaves the previous memento intact (mechanism:
//!   `MementoSaver::Fn`).
//! - Refuses directory, serialisation, write or rename failures with
//!   `FileSystemIO` or `SerializationError` (mechanism: `Result` propagated
//!   from `MementoSaver::Fn`).
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or directory: `MementoSaver` does not,
//!   so durability across power loss is not guaranteed.
//! - Does not validate the memento path or contents beyond what `MementoSaver`
//!   checks.

impl ApplicationRunTime {

	/// Saves application state atomically through `MementoSaver`.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::FileSystemIO` or `SerializationError` from
	/// `MementoSaver::Fn` when the directory, write, rename or serialisation
	/// fails.
	pub async fn SaveApplicationState(&self) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"lifecycle",

			"[ApplicationRunTime] Saving application state..."
		);

		crate::Environment::StorageProvider::Debouncer::FlushAllPendingWrites::Fn().await;

		let GlobalMemento =
			self.Environment.ApplicationState.Configuration.GetGlobalMemento();

		let GlobalMementoPath =
			self.Environment.ApplicationState.GlobalMementoPath.lock().clone();

		MementoSaver::Fn(&GlobalMementoPath, &GlobalMemento).await
	}
}

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::Internal::Persistence::MementoSaver,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
