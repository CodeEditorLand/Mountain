//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetActiveStackItem: GetActiveStackItem

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Returns the focused stack item, if one is recorded.
	pub fn GetActiveStackItem(&self) -> Option<serde_json::Value> {
		self.ActiveStackItem.lock().clone()
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Returns the focused stack item, if one is recorded.
	pub fn GetActiveStackItem(&self) -> Option<serde_json::Value> {
		self.Sessions.Read(|Snapshot| Snapshot.ActiveStackItem.clone())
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
