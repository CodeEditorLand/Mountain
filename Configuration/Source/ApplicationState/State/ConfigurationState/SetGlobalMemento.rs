//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalMemento: SetGlobalMemento

impl Struct {

	/// Sets all global memento storage.
	///
	/// Default mode replaces the entries of the shared concurrent map in
	/// place. `ReactorMementos` sends a typed `ReplaceAll` command to the
	/// global memento actor and awaits the published snapshot; the signature
	/// is `async fn` under that feature.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetGlobalMemento(&self, storage:HashMap<String, serde_json::Value>) {
		let Count = storage.len();

		ReplaceMemento(&self.MementoGlobalStorage, storage);

		dev_log!(
			"config",

			"[ConfigurationState] Global memento storage updated ({} keys)",

			Count
		);
	}

	/// Sets all global memento storage through the global memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn SetGlobalMemento(
		&self,

		storage:HashMap<String, serde_json::Value>,
	) {
		let Count = storage.len();

		self.MementoGlobalStorage.ReplaceAll(storage).await;

		dev_log!(
			"config",

			"[ConfigurationState] Global memento storage updated ({} keys)",

			Count
		);
	}
}

use std::collections::HashMap;

#[cfg(not(feature = "ReactorMementos"))]
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento::Fn as ReplaceMemento;

use crate::{ApplicationState::State::ConfigurationState::Struct, dev_log};
