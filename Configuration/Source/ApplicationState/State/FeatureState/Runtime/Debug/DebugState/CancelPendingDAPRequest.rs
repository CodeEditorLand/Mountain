//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::CancelPendingDAPRequest: CancelPendingDAPRequest

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Drops a pending DAP request that timed out or was abandoned.
	pub fn CancelPendingDAPRequest(&self, seq:u64) {
		self.PendingDAPRequests.lock().remove(&seq);
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Drops a pending DAP request that timed out or was abandoned.
	pub async fn CancelPendingDAPRequest(&self, seq:u64) {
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
