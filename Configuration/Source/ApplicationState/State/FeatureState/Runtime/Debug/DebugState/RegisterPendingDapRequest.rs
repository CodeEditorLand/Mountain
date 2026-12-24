//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterPendingDapRequest: RegisterPendingDapRequest

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Registers a pending DAP request for `seq` and returns its response
	/// receiver.
	pub fn RegisterPendingDapRequest(
		&self,

		seq:u64,
	) -> tokio::sync::oneshot::Receiver<serde_json::Value> {
		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		self.PendingDapRequests.lock().insert(seq, Sender);

		Receiver
	}
}
