//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterPendingDAPRequest: RegisterPendingDAPRequest

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Registers a pending DAP request for `seq` and returns its response
	/// receiver.
	pub fn RegisterPendingDAPRequest(
		&self,

		seq:u64,
	) -> tokio::sync::oneshot::Receiver<serde_json::Value> {
		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		self.PendingDAPRequests.lock().insert(seq, Sender);

		Receiver
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Registers a pending DAP request for `seq` and returns its response
	/// receiver.
	pub async fn RegisterPendingDAPRequest(
		&self,

		seq:u64,
	) -> tokio::sync::oneshot::Receiver<serde_json::Value> {
		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		self.Pending.Register(seq, Sender).await;

		Receiver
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
