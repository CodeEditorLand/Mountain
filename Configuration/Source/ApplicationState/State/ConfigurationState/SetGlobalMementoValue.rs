//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalMementoValue: SetGlobalMementoValue

impl Struct {

	/// Sets a value in global memento storage.
	///
	/// Default mode inserts into the shared concurrent map. `ReactorMementos`
	/// sends a typed `SetValue` command to the global memento actor and awaits
	/// the published snapshot; the signature is `async fn` under that feature.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetGlobalMementoValue(&self, key:String, value:serde_json::Value) {
		let _ = self.MementoGlobalStorage.insert(key.clone(), value);

		dev_log!(
			"config",

			"[ConfigurationState] Global memento value updated for key: {}",

			key
		);
	}

	/// Sets a value in global memento storage through the global memento
	/// reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn SetGlobalMementoValue(
		&self,

		key:String,

		value:serde_json::Value,
	) {
		self.MementoGlobalStorage.SetValue(key.clone(), value).await;

		dev_log!(
			"config",

			"[ConfigurationState] Global memento value updated for key: {}",

			key
		);
	}
}

use crate::{ApplicationState::State::ConfigurationState::Struct, dev_log};
