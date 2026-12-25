//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::CancelPendingDapRequest: CancelPendingDapRequest

impl Struct {
	/// Drops a pending DAP request that timed out or was abandoned.
	pub fn CancelPendingDapRequest(&self, seq:u64) {
		self.PendingDapRequests.lock().remove(&seq);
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
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};
