//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearAllMementoValues: ClearAllMementoValues

impl Struct {
	/// Default-mode synchronous core: clears the scope map and records the
	/// change events and target metadata.
	#[cfg(not(feature = "ReactorMementos"))]
	pub(crate) fn ApplyClearAllMementoValues(
		&self,

		Scope:MementoScope,

		External:bool,
	) {
		let Map = self.MementoMap(Scope);

		let HadEntries = !Map.is_empty();

		ReplaceMemento::Fn(Map, HashMap::new());

		self.MementoChangeRegistry.RecordClearAll(Scope, External, HadEntries);
	}

	/// Removes every entry of `Scope` and publishes one clear-all event
	/// (`Key: None`, `Kind: ClearAll`) when the scope had entries.
	///
	/// Target metadata for the scope is cleared. Under `ReactorMementos` the
	/// owning actor's reply is awaited before events are published.
	pub async fn ClearAllMementoValues(
		&self,

		Scope:MementoScope,

		External:bool,
	) {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.ApplyClearAllMementoValues(Scope, External);
		}

		#[cfg(feature = "ReactorMementos")]
		{
			let Handle = self.MementoHandle(Scope);

			let HadEntries = !Handle.IsEmpty();

			Handle.ClearAll().await;

			self.MementoChangeRegistry
				.RecordClearAll(Scope, External, HadEntries);
		}
	}
}

#[cfg(not(feature = "ReactorMementos"))]
use std::collections::HashMap;

#[cfg(not(feature = "ReactorMementos"))]
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento::Fn as ReplaceMemento;
use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::Enum as MementoScope,
	Struct,
};
