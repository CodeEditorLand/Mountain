//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::RememberTaskSignature: RememberTaskSignature

impl Struct {
	/// Remembers the id minted for a canonical task signature.
	pub fn RememberTaskSignature(&self, signature:String, id:u64) {
		let _ = self.TaskSignatures.insert(signature, id);

		let Keys:Vec<String> = self
			.TaskSignatures
			.range_cloned::<String, _>(..)
			.map(|(Signature, _)| Signature)
			.collect();

		if Keys.len() > MaxRetainedSignatures {
			let Excess = Keys.len() - MaxRetainedSignatures;

			for Signature in Keys.into_iter().take(Excess) {
				self.TaskSignatures.remove(&Signature);
			}
		}
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::{
		MaxRetainedSignatures::Const as MaxRetainedSignatures,
		Struct,
	},
	dev_log,
};
