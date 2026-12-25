//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::TaskIDForSignature: TaskIDForSignature

impl Struct {
	/// Returns the id remembered for a canonical task signature.
	pub fn TaskIDForSignature(&self, signature:&str) -> Option<u64> {
		self.TaskSignatures.read(signature, |_, ID| *ID)
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::Struct,
	dev_log,
};
