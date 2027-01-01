//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ResolvePendingDAPRequest: ResolvePendingDAPRequest

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Resolves the pending DAP request for `seq` with `Message`; returns
	/// whether a waiter existed.
	pub fn ResolvePendingDAPRequest(
		&self,

		seq:u64,

		Message:&serde_json::Value,
	) -> bool {
		match self.PendingDAPRequests.lock().remove(&seq) {
			Some(Sender) => Sender.send(Message.clone()).is_ok(),

			None => false,
		}
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Resolves the pending DAP request for `seq` with `Message`; returns
	/// whether a waiter existed.
	pub async fn ResolvePendingDAPRequest(
		&self,

		seq:u64,

		Message:&serde_json::Value,
	) -> bool {
		self.Pending.Resolve(seq, Message.clone()).await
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
