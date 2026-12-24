//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::NextDapSequence: NextDapSequence

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Allocates the next DAP request sequence number.
	pub fn NextDapSequence(&self) -> u64 {
		self.NextDapSeq.fetch_add(1, Ordering::SeqCst)
	}
}
