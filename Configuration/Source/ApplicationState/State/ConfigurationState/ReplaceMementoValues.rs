//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReplaceMementoValues: ReplaceMementoValues

impl StateConfigurationState {
	/// Default-mode synchronous core: replaces the scope map and records the
	/// per-key change events and target metadata.
	#[cfg(not(feature = "ReactorMementos"))]
	pub(crate) fn ApplyReplaceMementoValues(
		&self,

		Scope: MementoScope,

		Storage: BBTreeMap<String, Value>,

		External: bool,
	) {
		let Map = self.MementoMap(Scope);

		let Old: BBTreeMap<String, Value> =
			self.MementoChangeRegistry.Serialize(|| {
				let Old: BBTreeMap<String, Value> =
					Map.range_cloned::<String, _>(..).collect();

				ReplaceMemento::Fn(Map, Storage.clone());

				Old
			});

		self.MementoChangeRegistry
			.RecordReplaceAll(Scope, &Old, &Storage, External);
	}

	/// Replaces every entry of `Scope` with `Storage` and publishes per-key
	/// `Set`/`Clear` events for keys whose presence or value changed.
	///
	/// Target metadata is replaced from a `TARGET_KEY` entry in `Storage`
	/// when present, otherwise cleared. Under `ReactorMementos` the owning
	/// actor's reply is awaited before events are published.
	pub async fn ReplaceMementoValues(
		&self,

		Scope: MementoScope,

		Storage: BBTreeMap<String, Value>,

		External: bool,
	) {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.ApplyReplaceMementoValues(Scope, Storage, External);
		}

		#[cfg(feature = "ReactorMementos")]
		{
			let Handle = self.MementoHandle(Scope);

			// The actor captures the replaced map in the same serialized
			// command as the replacement. `None` means the actor rejected the
			// write, so no change event is published.
			if let Some(Old) =
				Handle.ReplaceAllReturningOld(Storage.clone()).await
			{
				self.MementoChangeRegistry
					.RecordReplaceAll(Scope, &Old, &Storage, External);
			}
		}
	}
}

use serde_json::Value;
use bbtree::unsync::BBTreeMap;

#[cfg(not(feature = "ReactorMementos"))]
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento;
use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
	StateConfigurationState,
};
