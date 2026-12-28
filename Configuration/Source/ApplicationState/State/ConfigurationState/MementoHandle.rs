//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoHandle: reactor-mode memento handle selection

impl Struct {

	/// Borrows the reactor-mode memento handle for `Scope`.
	pub(crate) fn MementoHandle(&self, Scope:MementoScope) -> &Handle {
		match Scope {
			MementoScope::Global => &self.MementoGlobalStorage,

			MementoScope::WorkSpace => &self.MementoWorkSpaceStorage,
		}
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::Enum as MementoScope,
	ReactorMemento::Handle::Handle,
	Struct,
};
