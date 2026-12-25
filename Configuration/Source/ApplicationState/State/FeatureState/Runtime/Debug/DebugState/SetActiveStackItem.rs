//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetActiveStackItem: SetActiveStackItem

impl Struct {
	/// Records the focused stack item (`stackFrame` or `thread` DTO).
	pub fn SetActiveStackItem(&self, Item:Option<serde_json::Value>) {
		*self.ActiveStackItem.lock() = Item;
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
