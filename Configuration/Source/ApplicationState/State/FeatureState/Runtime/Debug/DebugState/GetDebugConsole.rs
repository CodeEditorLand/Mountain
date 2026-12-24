//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugConsole: GetDebugConsole

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Returns the debug console snapshot recorded for `SessionID`.
	pub fn GetDebugConsole(&self, SessionID:&str) -> Option<serde_json::Value> {
		self.DebugConsoles.read(SessionID, |_, Entry| Entry.clone())
	}
}
