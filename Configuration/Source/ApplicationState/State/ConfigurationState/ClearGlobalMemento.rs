//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearGlobalMemento: ClearGlobalMemento

impl StateConfigurationState {

	/// Clears global memento storage.
	///
	/// Default mode empties the shared concurrent map in place.
	/// `ReactorMementos` sends a typed `ClearAll` command to the global
	/// memento actor and awaits the published snapshot; the signature is
	/// `async fn` under that feature. Both modes publish a clear-all change
	/// event through `ClearAllMementoValues`.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn ClearGlobalMemento(&self) {
		self.ApplyClearAllMementoValues(MementoScope::Global, false);

		dev_log!(
			"config",

			"[ConfigurationState] Global memento storage cleared"
		);
	}

	/// Clears global memento storage through the global memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn ClearGlobalMemento(&self) {
		self.ClearAllMementoValues(MementoScope::Global, false).await;

		dev_log!(
			"config",

			"[ConfigurationState] Global memento storage cleared"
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
