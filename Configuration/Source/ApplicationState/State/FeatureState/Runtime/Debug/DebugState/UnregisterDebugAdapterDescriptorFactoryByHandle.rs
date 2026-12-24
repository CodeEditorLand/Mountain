//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::UnregisterDebugAdapterDescriptorFactoryByHandle: UnregisterDebugAdapterDescriptorFactoryByHandle

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration::Struct as DebugAdapterDescriptorFactoryRegistration;

impl Struct {
	/// Removes the adapter descriptor factory whose handle matches.
	pub fn UnregisterDebugAdapterDescriptorFactoryByHandle(
		&self,

		handle:u32,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		let mut Keys = Vec::new();

		let _ = self.DebugAdapterDescriptorFactories.scan::<String, ()>(
			..,
			|DebugType, Factory| {
				if Factory.FactoryHandle == handle {
					Keys.push(DebugType.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		let mut Removed = None;

		for Key in Keys {
			Removed = self.DebugAdapterDescriptorFactories.remove(&Key);
		}

		Removed
	}
}
