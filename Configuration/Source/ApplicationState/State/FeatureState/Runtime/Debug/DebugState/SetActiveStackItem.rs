//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetActiveStackItem: SetActiveStackItem

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Records the focused stack item (`stackFrame` or `thread` DTO).
	pub fn SetActiveStackItem(&self, Item:Option<serde_json::Value>) {
		*self.ActiveStackItem.lock() = Item;
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Records the focused stack item (`stackFrame` or `thread` DTO).
	pub async fn SetActiveStackItem(&self, Item:Option<serde_json::Value>) {
		self.Sessions.SetActiveStackItem(Item).await;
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
