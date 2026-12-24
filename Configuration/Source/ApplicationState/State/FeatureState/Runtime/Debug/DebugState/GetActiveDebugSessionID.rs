//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetActiveDebugSessionID: GetActiveDebugSessionID

impl Struct {
	/// Returns the focused debug session id, if one is recorded.
	pub fn GetActiveDebugSessionID(&self) -> Option<String> {
		self.ActiveDebugSessionID.lock().clone()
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
