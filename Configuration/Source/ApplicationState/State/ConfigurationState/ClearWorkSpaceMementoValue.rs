//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearWorkSpaceMementoValue: ClearWorkSpaceMementoValue

impl Struct {

	/// Clears a value from workspace memento storage.
	///
	/// Default mode removes from the shared concurrent map. `ReactorMementos`
	/// sends a typed `ClearValue` command to the workspace memento actor and
	/// awaits the published snapshot; the signature is `async fn` under that
	/// feature.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn ClearWorkSpaceMementoValue(&self, key:&str) {
		self.MementoWorkSpaceStorage.remove(key);

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento value removed for key: {}",

			key
		);
	}

	/// Clears a value from workspace memento storage through the workspace
	/// memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn ClearWorkSpaceMementoValue(&self, key:&str) {
		self.MementoWorkSpaceStorage.ClearValue(key).await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento value removed for key: {}",

			key
		);
	}
}

use crate::{ApplicationState::State::ConfigurationState::Struct, dev_log};
