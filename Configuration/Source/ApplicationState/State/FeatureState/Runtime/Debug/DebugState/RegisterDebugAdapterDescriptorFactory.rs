//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugAdapterDescriptorFactory: RegisterDebugAdapterDescriptorFactory

impl Struct {
	/// Registers a debug adapter descriptor factory.
	pub fn RegisterDebugAdapterDescriptorFactory(
		&self,

		debug_type:String,

		factory_handle:u32,

		sidecar_identifier:String,
	) -> Result<(), String> {
		let _ = self.DebugAdapterDescriptorFactories.insert(
			debug_type,
			DebugAdapterDescriptorFactoryRegistration {
				FactoryHandle:factory_handle,
				SideCarIdentifier:sidecar_identifier,
			},
		);

		Ok(())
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
