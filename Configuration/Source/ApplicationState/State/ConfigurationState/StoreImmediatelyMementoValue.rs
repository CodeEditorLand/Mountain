//! # LibraryMountain::ApplicationState::State::ConfigurationState::StoreImmediatelyMementoValue: StoreImmediatelyMementoValue

impl StateConfigurationState {
	/// VS Code `storeImmediately`: writes `Value` under `Key` in `Scope`
	/// (recording `Target` metadata), or removes the key when `Value` is
	/// `None`, then awaits `FlushMemento` so persistence hooks run before
	/// returning.
	///
	/// JSON `null` is stored as a real value when wrapped in `Some`; removal
	/// is modeled by `None`, matching VS Code's `undefined`/`null` removal
	/// without changing the memento contract that allows storing `null`.
	pub async fn StoreImmediatelyMementoValue(
		&self,

		Scope: MementoScope,

		Key: String,

		ValueToStore: Option<serde_json::Value>,

		Target: MementoTarget,
	) {
		match ValueToStore {
			Some(Value) => {
				self.SetMementoValue(Scope, Key, Value, Some(Target), false)
					.await;
			},

			None => {
				self.ClearMementoValue(Scope, &Key, false).await;
			},
		}

		self.FlushMemento().await;
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Scope::MementoChangeScopeEnum as MementoScope,
		Target::Enum as MementoTarget,
	},
	StateConfigurationState,
};
