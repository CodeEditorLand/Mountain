//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetMementoKeysForTarget: GetMementoKeysForTarget

impl StateConfigurationState {
	/// Returns the keys present in `Scope` whose recorded storage target is
	/// `Target`, ascending. Mirrors VS Code `keys(scope, target)`: records
	/// whose target metadata has not propagated (untargeted legacy writes or
	/// metadata reset by a raw `TARGET_KEY` write) are excluded.
	pub fn GetMementoKeysForTarget(
		&self,

		Scope: MementoScope,

		Target: MementoTarget,
	) -> Vec<String> {
		let Present = self.MementoEntries(Scope);

		let mut Keys: Vec<String> = self
			.MementoChangeRegistry
			.KeysForTarget(Scope, Target)
			.into_iter()
			.filter(|Key| Present.contains_key(Key))
			.collect();

		Keys.sort();

		Keys
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Scope::MementoChangeScopeEnum as MementoScope,
		Target::Enum as MementoTarget,
	},
	StateConfigurationState,
};
