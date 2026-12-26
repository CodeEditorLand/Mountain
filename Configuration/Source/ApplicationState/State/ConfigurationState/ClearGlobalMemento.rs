//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearGlobalMemento: ClearGlobalMemento

impl Struct {

	/// Clears global memento storage.
	///
	/// Default mode empties the shared concurrent map in place.
	/// `ReactorMementos` sends a typed `ClearAll` command to the global
	/// memento actor and awaits the published snapshot; the signature is
	/// `async fn` under that feature.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn ClearGlobalMemento(&self) {
		ReplaceMemento(&self.MementoGlobalStorage, HashMap::new());

		dev_log!(
			"config",

			"[ConfigurationState] Global memento storage cleared"
		);
	}

	/// Clears global memento storage through the global memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn ClearGlobalMemento(&self) {
		self.MementoGlobalStorage.ClearAll().await;

		dev_log!(
			"config",

			"[ConfigurationState] Global memento storage cleared"
		);
	}
}

#[cfg(not(feature = "ReactorMementos"))]
use std::collections::HashMap;

#[cfg(not(feature = "ReactorMementos"))]
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento::Fn as ReplaceMemento;

use crate::{ApplicationState::State::ConfigurationState::Struct, dev_log};
