//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugConsole: GetDebugConsole

impl Struct {
	/// Returns the debug console snapshot recorded for `SessionID`.
	pub fn GetDebugConsole(&self, SessionID:&str) -> Option<serde_json::Value> {
		self.DebugConsoles.read(SessionID, |_, Entry| Entry.clone())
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
