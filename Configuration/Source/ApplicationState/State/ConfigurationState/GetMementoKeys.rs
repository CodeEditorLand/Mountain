//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetMementoKeys: GetMementoKeys

impl StateConfigurationState {
	/// Returns every key present in `Scope`, ascending, regardless of storage
	/// target metadata. Mirrors VS Code `keys(scope)` without a target.
	pub fn GetMementoKeys(&self, Scope: MementoScope) -> Vec<String> {
		let mut Keys: Vec<String> =
			self.MementoEntries(Scope).into_keys().collect();

		Keys.sort();

		Keys
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
	StateConfigurationState,
};
