//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMemento: GetWorkSpaceMemento

impl StateConfigurationState {

	/// Gets all workspace memento storage.
	///
	/// Default mode reads the shared concurrent map; `ReactorMementos` reads
	/// the latest immutable snapshot without taking a lock.
	pub fn GetWorkSpaceMemento(&self) -> BBTreeMap<String, serde_json::Value> {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.MementoWorkSpaceStorage.range_cloned::<String, _>(..).collect()
		}

		#[cfg(feature = "ReactorMementos")]
		{
			self.MementoWorkSpaceStorage.GetAll()
		}
	}
}


use crate::ApplicationState::State::ConfigurationState::StateConfigurationState;

use bbtree::unsync::BBTreeMap;
