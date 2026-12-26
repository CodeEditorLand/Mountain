//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugConfigurationProviders: GetAllDebugConfigurationProviders

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Gets all registered debug configuration providers.
	pub fn GetAllDebugConfigurationProviders(
		&self,
	) -> HashMap<String, DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviders.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Gets all registered debug configuration providers.
	pub fn GetAllDebugConfigurationProviders(
		&self,
	) -> HashMap<String, DebugConfigurationProviderRegistration> {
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

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugConfigurationProviderRegistration::Struct as DebugConfigurationProviderRegistration,
		DebugState::Struct,
	},
	dev_log,
};
