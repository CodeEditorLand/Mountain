//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceMementoValue: SetWorkSpaceMementoValue

impl Struct {

	/// Sets a value in workspace memento storage.
	///
	/// Default mode inserts into the shared concurrent map. `ReactorMementos`
	/// sends a typed `SetValue` command to the workspace memento actor and
	/// awaits the published snapshot; the signature is `async fn` under that
	/// feature.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetWorkSpaceMementoValue(
		&self,

		key:String,

		value:serde_json::Value,
	) {
		let _ = self.MementoWorkSpaceStorage.insert(key.clone(), value);

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento value updated for key: {}",

			key
		);
	}

	/// Sets a value in workspace memento storage through the workspace memento
	/// reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn SetWorkSpaceMementoValue(
		&self,

		key:String,

		value:serde_json::Value,
	) {
		self.MementoWorkSpaceStorage.SetValue(key.clone(), value).await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento value updated for key: {}",

			key
		);
	}
}

use crate::{ApplicationState::State::ConfigurationState::Struct, dev_log};
