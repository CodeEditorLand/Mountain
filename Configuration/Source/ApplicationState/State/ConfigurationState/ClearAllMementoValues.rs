//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearAllMementoValues: ClearAllMementoValues

impl StateConfigurationState {

	/// Default-mode synchronous core: clears the scope map and records the
	/// change events and target metadata.
	#[cfg(not(feature = "ReactorMementos"))]
	pub(crate) fn ApplyClearAllMementoValues(
		&self,

		Scope:MementoScope,

		External:bool,
	) {
		let Map = self.MementoMap(Scope);

		let HadEntries = self.MementoChangeRegistry.Serialize(|| {
			let HadEntries = !Map.is_empty();

			ReplaceMemento::Fn(Map, BBTreeMap::new());

			HadEntries
		});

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

			// The actor captures the cleared map in the same serialized command
			// as the clear. `None` means the actor rejected the write, so no
			// change event is published.
			if let Some(Old) = Handle.ClearAllReturningOld().await {
				self.MementoChangeRegistry.RecordClearAll(
					Scope,

					External,

					!Old.is_empty(),
				);
			}
		}
	}
}

#[cfg(not(feature = "ReactorMementos"))]

#[cfg(not(feature = "ReactorMementos"))]
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
	StateConfigurationState,
};

use bbtree::unsync::BBTreeMap;
