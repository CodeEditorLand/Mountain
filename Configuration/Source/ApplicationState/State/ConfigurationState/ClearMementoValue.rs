//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearMementoValue: ClearMementoValue

impl StateConfigurationState {
	/// Default-mode synchronous core: removes the key and records the scoped
	/// change events and target metadata.
	#[cfg(not(feature = "ReactorMementos"))]
	pub(crate) fn ApplyClearMementoValue(
		&self,

		Scope: MementoScope,

		Key: &str,

		External: bool,
	) {
		let Map = self.MementoMap(Scope);

		let Old = self.MementoChangeRegistry.Serialize(|| {
			let Old = Map.read(Key, |_, Stored| Stored.clone());

			Map.remove(Key);

			Old
		});

		self.MementoChangeRegistry.RecordClear(Scope, Key, Old, External);
	}

	/// Removes one memento key and publishes the scoped change events.
	///
	/// Clearing a missing key emits no value event and leaves target metadata
	/// unchanged. Under `ReactorMementos` the owning actor's reply is awaited
	/// before events are published.
	pub async fn ClearMementoValue(
		&self,

		Scope: MementoScope,

		Key: &str,

		External: bool,
	) {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.ApplyClearMementoValue(Scope, Key, External);
		}

		#[cfg(feature = "ReactorMementos")]
		{
			let Handle = self.MementoHandle(Scope);

			// The actor captures the removed value in the same serialized
			// command as the removal. `None` means the actor rejected the
			// write, so no change event is published.
			if let Some(Old) = Handle.TakeValue(Key).await {
				self.MementoChangeRegistry
					.RecordClear(Scope, Key, Old, External);
			}
		}
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
	StateConfigurationState,
};
