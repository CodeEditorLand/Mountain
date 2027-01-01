//! # LibraryMountain::ApplicationState::State::ConfigurationState::StoreImmediatelyGlobalMementoValue: StoreImmediatelyGlobalMementoValue

impl StateConfigurationState {

	/// Writes or removes (`None`) a global memento value with `Target`
	/// metadata, then awaits `FlushMemento`.
	pub async fn StoreImmediatelyGlobalMementoValue(
		&self,

		key:String,

		value:Option<serde_json::Value>,

		target:MementoTarget,
	) {
		self.StoreImmediatelyMementoValue(
			MementoScope::Global,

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
