//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration: DebugAdapterDescriptorFactoryRegistration

/// Debug adapter descriptor factory registration info
#[derive(Clone, Debug)]
pub struct Struct {
	/// The factory handle
	pub FactoryHandle:u32,

	/// The sidecar identifier hosting this factory
	pub SideCarIdentifier:String,
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::dev_log;
