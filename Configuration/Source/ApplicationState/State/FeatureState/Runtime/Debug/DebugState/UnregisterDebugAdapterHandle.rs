//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::UnregisterDebugAdapterHandle: UnregisterDebugAdapterHandle

impl Struct {
	/// Removes the ext-host debug adapter handle for `SessionID`.
	pub fn UnregisterDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.DebugAdapterHandles.remove(SessionID)
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
