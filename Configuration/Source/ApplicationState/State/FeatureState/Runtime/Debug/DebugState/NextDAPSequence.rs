//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::NextDAPSequence: NextDAPSequence

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Allocates the next DAP request sequence number.
	pub fn NextDAPSequence(&self) -> u64 {
		self.NextDAPSeq.fetch_add(1, Ordering::SeqCst)
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Allocates the next DAP request sequence number.
	pub async fn NextDAPSequence(&self) -> u64 {
		self.Pending.NextSequence().await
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
