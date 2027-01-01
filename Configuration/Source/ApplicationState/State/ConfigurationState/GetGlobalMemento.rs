//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMemento: GetGlobalMemento

impl StateConfigurationState {

	/// Gets all global memento storage.
	///
	/// Default mode reads the shared concurrent map; `ReactorMementos` reads
	/// the latest immutable snapshot without taking a lock.
	pub fn GetGlobalMemento(&self) -> BBTreeMap<String, serde_json::Value> {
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


use crate::ApplicationState::State::ConfigurationState::StateConfigurationState;

use bbtree::unsync::BBTreeMap;
