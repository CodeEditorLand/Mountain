//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoEntries: detached memento map copy

impl StateConfigurationState {

	/// Returns a detached copy of `Scope`'s current memento map in both modes.
	pub(crate) fn MementoEntries(
		&self,

		Scope:MementoScope,
	) -> BBTreeMap<String, Value> {
		#[cfg(not(feature = "ReactorMementos"))]
		{
			self.MementoMap(Scope).range_cloned::<String, _>(..).collect()
		}

		#[cfg(feature = "ReactorMementos")]
		{
			self.MementoHandle(Scope).GetAll()
		}
	}
}


use serde_json::Value;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::Scope::MementoChangeScopeEnum as MementoScope,
	StateConfigurationState,
};

use bbtree::unsync::BBTreeMap;
