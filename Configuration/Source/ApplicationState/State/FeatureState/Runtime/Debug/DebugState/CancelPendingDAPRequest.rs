//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::CancelPendingDAPRequest: CancelPendingDAPRequest

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Drops a pending DAP request that timed out or was abandoned.
	pub fn CancelPendingDAPRequest(&self, seq:u64) {
		self.PendingDAPRequests.lock().remove(&seq);
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Drops a pending DAP request that timed out or was abandoned.
	pub async fn CancelPendingDAPRequest(&self, seq:u64) {
		self.Pending.Cancel(seq).await;
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};
