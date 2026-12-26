//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ResolvePendingDapRequest: ResolvePendingDapRequest

#[cfg(not(feature = "ReactorDebug"))]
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

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Resolves the pending DAP request for `seq` with `Message`; returns
	/// whether a waiter existed.
	pub async fn ResolvePendingDapRequest(
		&self,

		seq:u64,

		Message:&serde_json::Value,
	) -> bool {
		self.Pending.Resolve(seq, Message.clone()).await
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
