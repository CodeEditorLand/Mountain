//! # Mountain::RunTime::Shutdown::SaveApplicationState
//!
//! ## What this is
//!
//! Persists the global memento to disk before the runtime tears down through
//! `MementoSaver::Fn` (parent directory created, pretty JSON written to a
//! temp file then atomically renamed over the target).
//!
//! ## What it refuses
//!
//! - Directory, serialisation, write or rename failures: `FileSystemIO` /
//!   `SerializationError` from `MementoSaver`; a non-atomic overwrite (a crash
//!   mid-write must leave the previous memento intact).

use ::Common::Error::Common;

use crate::{
	ApplicationState::Internal::Persistence::MementoSaver,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

impl ApplicationRunTime {
	/// Saves application state atomically through `MementoSaver`.
	pub async fn SaveApplicationState(&self) -> Result<(), Common::Enum> {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Saving application state..."
		);

		let GlobalMemento =
			self.Environment.ApplicationState.Configuration.GetGlobalMemento();

		let GlobalMementoPath =
			self.Environment.ApplicationState.GlobalMementoPath.lock().clone();

		MementoSaver::Fn(&GlobalMementoPath, &GlobalMemento)
	}
}
