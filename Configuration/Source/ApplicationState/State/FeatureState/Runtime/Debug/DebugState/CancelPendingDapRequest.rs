//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::CancelPendingDapRequest: CancelPendingDapRequest

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Drops a pending DAP request that timed out or was abandoned.
	pub fn CancelPendingDapRequest(&self, seq:u64) {
		self.PendingDapRequests.lock().remove(&seq);
	}
}
