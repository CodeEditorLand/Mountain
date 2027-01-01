//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetActiveStackItem: GetActiveStackItem

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Returns the focused stack item, if one is recorded.
	pub fn GetActiveStackItem(&self) -> Option<serde_json::Value> {
		self.ActiveStackItem.lock().clone()
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Returns the focused stack item, if one is recorded.
	pub fn GetActiveStackItem(&self) -> Option<serde_json::Value> {
		self.Sessions.Read(|Snapshot| Snapshot.ActiveStackItem.clone())
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};
