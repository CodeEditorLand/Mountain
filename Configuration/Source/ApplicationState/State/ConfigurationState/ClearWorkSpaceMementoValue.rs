//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearWorkSpaceMementoValue: ClearWorkSpaceMementoValue

impl StateConfigurationState {

	/// Clears a value from workspace memento storage.
	///
	/// Default mode removes from the shared concurrent map. `ReactorMementos`
	/// sends a typed `ClearValue` command to the workspace memento actor and
	/// awaits the published snapshot; the signature is `async fn` under that
	/// feature. Both modes publish the scoped change event through
	/// `ClearMementoValue`.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn ClearWorkSpaceMementoValue(&self, key:&str) {
		self.ApplyClearMementoValue(MementoScope::WorkSpace, key, false);

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento value removed for key: {}",

			key
		);
	}

	/// Clears a value from workspace memento storage through the workspace
	/// memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn ClearWorkSpaceMementoValue(&self, key:&str) {
		self.ClearMementoValue(MementoScope::WorkSpace, key, false).await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento value removed for key: {}",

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
