//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugAdapterDescriptorFactories: GetAllDebugAdapterDescriptorFactories

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Gets all registered debug adapter descriptor factories.
	pub fn GetAllDebugAdapterDescriptorFactories(
		&self,
	) -> HashMap<String, DebugAdapterDescriptorFactoryRegistration> {
		self.DebugAdapterDescriptorFactories
			.range_cloned::<String, _>(..)
			.collect()
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Gets all registered debug adapter descriptor factories.
	pub fn GetAllDebugAdapterDescriptorFactories(
		&self,
	) -> HashMap<String, DebugAdapterDescriptorFactoryRegistration> {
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
		DebugAdapterDescriptorFactoryRegistration::Struct as DebugAdapterDescriptorFactoryRegistration,
		DebugState::Struct,
	},
	dev_log,
};
