//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMementoKeysForTarget: GetGlobalMementoKeysForTarget

impl StateConfigurationState {
	/// Returns the keys present in global memento storage whose recorded
	/// storage target is `target`, ascending.
	pub fn GetGlobalMementoKeysForTarget(
		&self,

		target: MementoTarget,
	) -> Vec<String> {
		self.GetMementoKeysForTarget(MementoScope::Global, target)
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Scope::MementoChangeScopeEnum as MementoScope,
		Target::Enum as MementoTarget,
	},
	StateConfigurationState,
};
