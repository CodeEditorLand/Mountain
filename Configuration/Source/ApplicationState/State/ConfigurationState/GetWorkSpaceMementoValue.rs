//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMementoValue: GetWorkSpaceMementoValue

impl StateConfigurationState {
	/// Gets a value from workspace memento storage.
	///
	/// Default mode reads the shared concurrent map; `ReactorMementos` reads
	/// the latest immutable snapshot without taking a lock.
	pub fn GetWorkSpaceMementoValue(
		&self,

		key: &str,
	) -> Option<serde_json::Value> {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.MementoWorkSpaceStorage.read(key, |_, Value| Value.clone())
		}

		#[cfg(feature = "ReactorMementos")]
		{
			self.MementoWorkSpaceStorage.GetValue(key)
		}
	}
}

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState;
