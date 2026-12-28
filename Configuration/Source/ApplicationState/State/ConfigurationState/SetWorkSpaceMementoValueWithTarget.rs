//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceMementoValueWithTarget: SetWorkSpaceMementoValueWithTarget

impl Struct {

	/// Writes a workspace memento value and records `Target` metadata,
	/// emitting the scoped change events with `External: false`.
	pub async fn SetWorkSpaceMementoValueWithTarget(
		&self,

		key:String,

		value:serde_json::Value,

		target:MementoTarget,
	) {
		self.SetMementoValue(
			MementoScope::WorkSpace,

			key,

			value,

			Some(target),

			false,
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
