//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugConfigurationProviders: GetAllDebugConfigurationProviders

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Gets all registered debug configuration providers.
	pub fn GetAllDebugConfigurationProviders(
		&self,
	) -> BBTreeMap<String, DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviders.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Gets all registered debug configuration providers.
	pub fn GetAllDebugConfigurationProviders(
		&self,
	) -> BBTreeMap<String, DebugConfigurationProviderRegistration> {
		self.Registry.Read(|Snapshot| {
			Snapshot
				.DebugConfigurationProviders
				.iter()
				.map(|(DebugType, Provider)| {
					(DebugType.clone(), Provider.clone())
				})
				.collect()
		})
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use bbtree::unsync::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
