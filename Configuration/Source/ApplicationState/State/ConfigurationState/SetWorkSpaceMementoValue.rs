//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceMementoValue: SetWorkSpaceMementoValue

impl StateConfigurationState {

	/// Sets a value in workspace memento storage.
	///
	/// Default mode inserts into the shared concurrent map. `ReactorMementos`
	/// sends a typed `SetValue` command to the workspace memento actor and
	/// awaits the published snapshot; the signature is `async fn` under that
	/// feature. Both modes publish the scoped change event through
	/// `SetMementoValue`.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetWorkSpaceMementoValue(
		&self,

		key:String,

		value:serde_json::Value,
	) {
		self.ApplySetMementoValue(
			MementoScope::WorkSpace,

			key.clone(),

			value,

			None,

			false,
		);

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
		self.SetMementoValue(
			MementoScope::WorkSpace,

			key.clone(),

			value,

			None,

			false,
		)
		.await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento value updated for key: {}",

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
