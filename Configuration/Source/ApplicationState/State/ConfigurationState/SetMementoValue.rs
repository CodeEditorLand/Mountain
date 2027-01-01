//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetMementoValue: SetMementoValue

impl StateConfigurationState {
	/// Default-mode synchronous core: writes the map and records the scoped
	/// change events and target metadata.
	#[cfg(not(feature = "ReactorMementos"))]
	pub(crate) fn ApplySetMementoValue(
		&self,

		Scope: MementoScope,

		Key: String,

		Value: Value,

		Target: Option<MementoTarget>,

		External: bool,
	) {
		let Map = self.MementoMap(Scope);

		let Old = self.MementoChangeRegistry.Serialize(|| {
			let Old = Map.read(Key.as_str(), |_, Stored| Stored.clone());

			let _ = Map.insert(Key.clone(), Value.clone());

			Old
		});

		self.MementoChangeRegistry
			.RecordSet(Scope, &Key, Old, Value, Target, External);
	}

	/// Writes one memento value and publishes the scoped change events.
	///
	/// `Target` records storage-target metadata for the key; `None` drops any
	/// prior target metadata for the key (metadata has not propagated).
	/// `External` marks the event as originating outside this process. In
	/// default mode the map write happens synchronously; under
	/// `ReactorMementos` the owning actor's reply is awaited first.
	pub async fn SetMementoValue(
		&self,

		Scope: MementoScope,

		Key: String,

		Value: Value,

		Target: Option<MementoTarget>,

		External: bool,
	) {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.ApplySetMementoValue(Scope, Key, Value, Target, External);
		}

		#[cfg(feature = "ReactorMementos")]
		{
			let Handle = self.MementoHandle(Scope);

			// The actor captures the replaced value in the same serialized
			// command as the write. `None` means the actor rejected the write,
			// so no change event is published.
			if let Some(Old) =
				Handle.SwapValue(Key.clone(), Value.clone()).await
			{
				self.MementoChangeRegistry
					.RecordSet(Scope, &Key, Old, Value, Target, External);
			}
		}
	}
}

use serde_json::Value;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Scope::MementoChangeScopeEnum as MementoScope,
		Target::Enum as MementoTarget,
	},
	StateConfigurationState,
};
