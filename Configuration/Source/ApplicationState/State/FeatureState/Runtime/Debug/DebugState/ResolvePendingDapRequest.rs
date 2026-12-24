//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ResolvePendingDapRequest: ResolvePendingDapRequest

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Resolves the pending DAP request for `seq` with `Message`; returns
	/// whether a waiter existed.
	pub fn ResolvePendingDapRequest(
		&self,

		seq:u64,

		Message:&serde_json::Value,
	) -> bool {
		match self.PendingDapRequests.lock().remove(&seq) {
			Some(Sender) => Sender.send(Message.clone()).is_ok(),

			None => false,
		}
	}
}
