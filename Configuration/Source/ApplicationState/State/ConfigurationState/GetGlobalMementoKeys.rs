//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMementoKeys: GetGlobalMementoKeys

impl Struct {

	/// Returns every key present in global memento storage, ascending,
	/// regardless of storage target metadata.
	pub fn GetGlobalMementoKeys(&self) -> Vec<String> {
		self.GetMementoKeys(MementoScope::Global)
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::Enum as MementoScope,
	Struct,
};
