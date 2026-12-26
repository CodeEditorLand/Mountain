//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearMementoValue: ClearMementoValue

impl Struct {
	/// Default-mode synchronous core: removes the key and records the scoped
	/// change events and target metadata.
	#[cfg(not(feature = "ReactorMementos"))]
	pub(crate) fn ApplyClearMementoValue(
		&self,

		Scope:MementoScope,

		Key:&str,

		External:bool,
	) {
		let Map = self.MementoMap(Scope);

		let Old = Map.read(Key, |_, Stored| Stored.clone());

		Map.remove(Key);

		self.MementoChangeRegistry.RecordClear(Scope, Key, Old, External);
	}

	/// Removes one memento key and publishes the scoped change events.
	///
	/// Clearing a missing key emits no value event and leaves target metadata
	/// unchanged. Under `ReactorMementos` the owning actor's reply is awaited
	/// before events are published.
	pub async fn ClearMementoValue(
		&self,

		Scope:MementoScope,

		Key:&str,

		External:bool,
	) {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.ApplyClearMementoValue(Scope, Key, External);
		}

		#[cfg(feature = "ReactorMementos")]
		{
			let Handle = self.MementoHandle(Scope);

			let Old = Handle.GetValue(Key);

			Handle.ClearValue(Key).await;

			self.MementoChangeRegistry.RecordClear(Scope, Key, Old, External);
		}
	}
}

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::Enum as MementoScope,
	Struct,
};
