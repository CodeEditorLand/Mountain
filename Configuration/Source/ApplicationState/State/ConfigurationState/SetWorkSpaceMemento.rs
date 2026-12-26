//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceMemento: SetWorkSpaceMemento

impl Struct {

	/// Sets all workspace memento storage.
	///
	/// Default mode replaces the entries of the shared concurrent map in
	/// place. `ReactorMementos` sends a typed `ReplaceAll` command to the
	/// workspace memento actor and awaits the published snapshot; the
	/// signature is `async fn` under that feature.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetWorkSpaceMemento(
		&self,

		storage:HashMap<String, serde_json::Value>,
	) {
		let Count = storage.len();

		ReplaceMemento(&self.MementoWorkSpaceStorage, storage);

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento storage updated ({} keys)",

			Count
		);
	}

	/// Sets all workspace memento storage through the workspace memento
	/// reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn SetWorkSpaceMemento(
		&self,

		storage:HashMap<String, serde_json::Value>,
	) {
		let Count = storage.len();

		self.MementoWorkSpaceStorage.ReplaceAll(storage).await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento storage updated ({} keys)",

			Count
		);
	}
}

use std::collections::HashMap;

#[cfg(not(feature = "ReactorMementos"))]
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento::Fn as ReplaceMemento;

use crate::{ApplicationState::State::ConfigurationState::Struct, dev_log};
