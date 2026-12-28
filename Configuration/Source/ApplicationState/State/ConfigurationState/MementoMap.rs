//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoMap: default-mode memento map selection

impl Struct {

	/// Borrows the default-mode memento map for `Scope`.
	pub(crate) fn MementoMap(
		&self,

		Scope:MementoScope,
	) -> &BBTreeMap<String, Value> {
		match Scope {
			MementoScope::Global => self.MementoGlobalStorage.as_ref(),

			MementoScope::WorkSpace => self.MementoWorkSpaceStorage.as_ref(),
		}
	}
}

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::Enum as MementoScope,
	Struct,
};
