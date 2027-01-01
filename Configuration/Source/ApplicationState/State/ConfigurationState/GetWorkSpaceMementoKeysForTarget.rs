//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMementoKeysForTarget: GetWorkSpaceMementoKeysForTarget

impl StateConfigurationState {
	/// Returns the keys present in workspace memento storage whose recorded
	/// storage target is `target`, ascending.
	pub fn GetWorkSpaceMementoKeysForTarget(
		&self,

		target: MementoTarget,
	) -> Vec<String> {
		self.GetMementoKeysForTarget(MementoScope::WorkSpace, target)
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Scope::MementoChangeScopeEnum as MementoScope,
		Target::Enum as MementoTarget,
	},
	StateConfigurationState,
};
