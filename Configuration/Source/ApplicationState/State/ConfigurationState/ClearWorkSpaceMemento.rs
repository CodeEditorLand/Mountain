//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearWorkSpaceMemento: ClearWorkSpaceMemento

impl StateConfigurationState {

	/// Clears workspace memento storage.
	///
	/// Default mode empties the shared concurrent map in place.
	/// `ReactorMementos` sends a typed `ClearAll` command to the workspace
	/// memento actor and awaits the published snapshot; the signature is
	/// `async fn` under that feature. Both modes publish a clear-all change
	/// event through `ClearAllMementoValues`.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn ClearWorkSpaceMemento(&self) {
		self.ApplyClearAllMementoValues(MementoScope::WorkSpace, false);

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento storage cleared"
		);
	}

	/// Clears workspace memento storage through the workspace memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn ClearWorkSpaceMemento(&self) {
		self.ClearAllMementoValues(MementoScope::WorkSpace, false).await;

		dev_log!(
			"config",

			"[ConfigurationState] Workspace memento storage cleared"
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
