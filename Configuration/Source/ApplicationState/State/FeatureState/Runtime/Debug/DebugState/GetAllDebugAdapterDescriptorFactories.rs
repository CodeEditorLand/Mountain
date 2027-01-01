//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugAdapterDescriptorFactories: GetAllDebugAdapterDescriptorFactories

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Gets all registered debug adapter descriptor factories.
	pub fn GetAllDebugAdapterDescriptorFactories(
		&self,
	) -> BBTreeMap<String, DebugAdapterDescriptorFactoryRegistration> {
		self.DebugAdapterDescriptorFactories
			.range_cloned::<String, _>(..)
			.collect()
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Gets all registered debug adapter descriptor factories.
	pub fn GetAllDebugAdapterDescriptorFactories(
		&self,
	) -> BBTreeMap<String, DebugAdapterDescriptorFactoryRegistration> {
		self.Registry.Read(|Snapshot| {
			Snapshot
				.DebugAdapterDescriptorFactories
				.iter()
				.map(|(DebugType, Factory)| {
					(DebugType.clone(), Factory.clone())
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
		DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
