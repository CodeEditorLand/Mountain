//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugAdapterDescriptorFactory: GetDebugAdapterDescriptorFactory

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Gets a debug adapter descriptor factory registration by debug type.
	pub fn GetDebugAdapterDescriptorFactory(
		&self,

		debug_type:&str,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		self.DebugAdapterDescriptorFactories
			.read(debug_type, |_, Factory| Factory.clone())
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Gets a debug adapter descriptor factory registration by debug type.
	pub fn GetDebugAdapterDescriptorFactory(
		&self,

		debug_type:&str,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		self.Registry.Read(|Snapshot| {
			Snapshot.DebugAdapterDescriptorFactories.get(debug_type).cloned()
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
