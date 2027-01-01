//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMementoKeys: GetWorkSpaceMementoKeys

impl StateConfigurationState {

	/// Returns every key present in workspace memento storage, ascending,
	/// regardless of storage target metadata.
	pub fn GetWorkSpaceMementoKeys(&self) -> Vec<String> {
		self.GetMementoKeys(MementoScope::WorkSpace)
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
	StateConfigurationState,
};
