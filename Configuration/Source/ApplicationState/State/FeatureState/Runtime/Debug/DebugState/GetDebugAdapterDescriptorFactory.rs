//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugAdapterDescriptorFactory: GetDebugAdapterDescriptorFactory

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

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
impl DebugDebugStateRow {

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

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
