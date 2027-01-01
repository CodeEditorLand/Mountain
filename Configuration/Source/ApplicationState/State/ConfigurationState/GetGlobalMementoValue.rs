//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMementoValue: GetGlobalMementoValue

impl StateConfigurationState {
	/// Gets a value from global memento storage.
	///
	/// Default mode reads the shared concurrent map; `ReactorMementos` reads
	/// the latest immutable snapshot without taking a lock.
	pub fn GetGlobalMementoValue(
		&self,

		key: &str,
	) -> Option<serde_json::Value> {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.MementoGlobalStorage.read(key, |_, Value| Value.clone())
		}

		#[cfg(feature = "ReactorMementos")]
		{
			self.MementoGlobalStorage.GetValue(key)
		}
	}
}

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState;
