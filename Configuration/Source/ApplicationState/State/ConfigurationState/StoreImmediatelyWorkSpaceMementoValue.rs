//! # LibraryMountain::ApplicationState::State::ConfigurationState::StoreImmediatelyWorkSpaceMementoValue: StoreImmediatelyWorkSpaceMementoValue

impl Struct {

	/// Writes or removes (`None`) a workspace memento value with `Target`
	/// metadata, then awaits `FlushMemento`.
	pub async fn StoreImmediatelyWorkSpaceMementoValue(
		&self,

		key:String,

		value:Option<serde_json::Value>,

		target:MementoTarget,
	) {
		self.StoreImmediatelyMementoValue(
			MementoScope::WorkSpace,

			key,

			value,

			target,
		)
		.await;
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Scope::Enum as MementoScope,
		Target::Enum as MementoTarget,
	},
	Struct,
};
