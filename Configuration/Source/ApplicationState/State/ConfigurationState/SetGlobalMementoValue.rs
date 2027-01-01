//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalMementoValue: SetGlobalMementoValue

impl StateConfigurationState {

	/// Sets a value in global memento storage.
	///
	/// Default mode inserts into the shared concurrent map. `ReactorMementos`
	/// sends a typed `SetValue` command to the global memento actor and awaits
	/// the published snapshot; the signature is `async fn` under that feature.
	/// Both modes publish the scoped change event through `SetMementoValue`.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetGlobalMementoValue(&self, key:String, value:serde_json::Value) {
		self.ApplySetMementoValue(
			MementoScope::Global,

			key.clone(),

			value,

			None,

			false,
		);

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
		self.SetMementoValue(
			MementoScope::Global,

			key.clone(),

			value,

			None,

			false,
		)
		.await;

		dev_log!(
			"config",

			"[ConfigurationState] Global memento value updated for key: {}",

			key
		);
	}
}

use crate::{
	ApplicationState::State::ConfigurationState::{
		MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
		StateConfigurationState,
	},
	dev_log,
};
