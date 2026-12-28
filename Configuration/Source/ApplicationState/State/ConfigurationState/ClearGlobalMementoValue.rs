//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearGlobalMementoValue: ClearGlobalMementoValue

impl Struct {

	/// Removes a global memento value and its target metadata, emitting the
	/// scoped change events with `External: false`.
	pub async fn ClearGlobalMementoValue(&self, key:&str) {
		self.ClearMementoValue(MementoScope::Global, key, false).await;
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::Enum as MementoScope,
	Struct,
};
