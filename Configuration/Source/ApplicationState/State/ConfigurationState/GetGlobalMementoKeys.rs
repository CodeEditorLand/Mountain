//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMementoKeys: GetGlobalMementoKeys

impl StateConfigurationState {

	/// Returns every key present in global memento storage, ascending,
	/// regardless of storage target metadata.
	pub fn GetGlobalMementoKeys(&self) -> Vec<String> {
		self.GetMementoKeys(MementoScope::Global)
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
	StateConfigurationState,
};
