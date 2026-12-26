//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::CancelPendingDapRequest: CancelPendingDapRequest

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Drops a pending DAP request that timed out or was abandoned.
	pub fn CancelPendingDapRequest(&self, seq:u64) {
		self.PendingDapRequests.lock().remove(&seq);
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Drops a pending DAP request that timed out or was abandoned.
	pub async fn CancelPendingDapRequest(&self, seq:u64) {
		self.Pending.Cancel(seq).await;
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
