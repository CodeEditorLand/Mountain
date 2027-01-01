//! # LibraryMountain::ApplicationState::State::ConfigurationState::StoreImmediatelyWorkSpaceMementoValue: StoreImmediatelyWorkSpaceMementoValue

impl StateConfigurationState {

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
		Scope::MementoChangeScopeEnum as MementoScope,
		Target::Enum as MementoTarget,
	},
	StateConfigurationState,
};
