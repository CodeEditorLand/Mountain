//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::TaskIDForSignature: TaskIDForSignature

impl Struct {
	/// Returns the id remembered for a canonical task signature.
	pub fn TaskIDForSignature(&self, signature:&str) -> Option<u64> {
		self.TaskSignatures.read(signature, |_, ID| *ID)
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
