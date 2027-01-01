//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalMemento: SetGlobalMemento

impl StateConfigurationState {
	/// Sets all global memento storage.
	///
	/// Default mode replaces the entries of the shared concurrent map in
	/// place. `ReactorMementos` sends a typed `ReplaceAll` command to the
	/// global memento actor and awaits the published snapshot; the signature
	/// is `async fn` under that feature. Both modes publish per-key change
	/// events through `ReplaceMementoValues`.
	#[cfg(not(feature = "ReactorMementos"))]
	pub fn SetGlobalMemento(
		&self,

		storage: BBTreeMap<String, serde_json::Value>,
	) {
		let Count = storage.len();

		self.ApplyReplaceMementoValues(MementoScope::Global, storage, false);

		dev_log!(
			"config",
			"[ConfigurationState] Global memento storage updated ({} keys)",
			Count
		);
	}

	/// Sets all global memento storage through the global memento reactor.
	#[cfg(feature = "ReactorMementos")]
	pub async fn SetGlobalMemento(
		&self,

		storage: BBTreeMap<String, serde_json::Value>,
	) {
		let Count = storage.len();

		self.ReplaceMementoValues(MementoScope::Global, storage, false).await;

		dev_log!(
			"config",
			"[ConfigurationState] Global memento storage updated ({} keys)",
			Count
		);
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::State::ConfigurationState::{
		MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
		StateConfigurationState,
	},
	dev_log,
};
