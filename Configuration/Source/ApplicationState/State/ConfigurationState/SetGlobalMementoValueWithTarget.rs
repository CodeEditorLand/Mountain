//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalMementoValueWithTarget: SetGlobalMementoValueWithTarget

impl StateConfigurationState {

	/// Writes a global memento value and records `Target` metadata, emitting
	/// the scoped change events with `External: false`.
	pub async fn SetGlobalMementoValueWithTarget(
		&self,

		key:String,

		value:serde_json::Value,

		target:MementoTarget,
	) {
		self.SetMementoValue(
			MementoScope::Global,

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
		Scope::MementoChangeScopeEnum as MementoScope,
		Target::Enum as MementoTarget,
	},
	StateConfigurationState,
};
