//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceMemento: SetWorkSpaceMemento

impl Struct {

	/// Sets all workspace memento storage.
	///
	/// Default mode replaces the entries of the shared concurrent map in
	/// place. `ReactorMementos` sends a typed `ReplaceAll` command to the
	/// workspace memento actor and awaits the published snapshot; the
	/// signature is `async fn` under that feature. Both modes publish per-key
	/// change events through `ReplaceMementoValues`.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetWorkSpaceMemento(
		&self,

		storage:HashMap<String, serde_json::Value>,
	) {
		let Count = storage.len();

		self.ApplyReplaceMementoValues(MementoScope::WorkSpace, storage, false);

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

		self.ReplaceMementoValues(MementoScope::WorkSpace, storage, false)
			.await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento storage updated ({} keys)",

			Count
		);
	}
}

use std::collections::HashMap;

use crate::{
	ApplicationState::State::ConfigurationState::{
		MementoChange::Scope::Enum as MementoScope,
		Struct,
	},
	dev_log,
};
