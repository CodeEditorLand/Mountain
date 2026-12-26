//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearWorkSpaceMemento: ClearWorkSpaceMemento

impl Struct {

	/// Clears workspace memento storage.
	///
	/// Default mode empties the shared concurrent map in place.
	/// `ReactorMementos` sends a typed `ClearAll` command to the workspace
	/// memento actor and awaits the published snapshot; the signature is
	/// `async fn` under that feature.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn ClearWorkSpaceMemento(&self) {
		ReplaceMemento(&self.MementoWorkSpaceStorage, HashMap::new());

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento storage cleared"
		);
	}

	/// Clears workspace memento storage through the workspace memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn ClearWorkSpaceMemento(&self) {
		self.MementoWorkSpaceStorage.ClearAll().await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento storage cleared"
		);
	}
}

#[cfg(not(feature = "ReactorMementos"))]
use std::collections::HashMap;

#[cfg(not(feature = "ReactorMementos"))]
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento::Fn as ReplaceMemento;

use crate::{ApplicationState::State::ConfigurationState::Struct, dev_log};
