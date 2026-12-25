//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetActiveStackItem: GetActiveStackItem

impl Struct {
	/// Returns the focused stack item, if one is recorded.
	pub fn GetActiveStackItem(&self) -> Option<serde_json::Value> {
		self.ActiveStackItem.lock().clone()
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
