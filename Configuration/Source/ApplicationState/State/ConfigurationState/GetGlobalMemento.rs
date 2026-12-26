//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMemento: GetGlobalMemento

impl Struct {

	/// Gets all global memento storage.
	///
	/// Default mode reads the shared concurrent map; `ReactorMementos` reads
	/// the latest immutable snapshot without taking a lock.
	pub fn GetGlobalMemento(&self) -> HashMap<String, serde_json::Value> {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.MementoGlobalStorage.range_cloned::<String, _>(..).collect()
		}

		#[cfg(feature = "ReactorMementos")]
		{
			self.MementoGlobalStorage.GetAll()
		}
	}
}

use std::collections::HashMap;

use crate::ApplicationState::State::ConfigurationState::Struct;
