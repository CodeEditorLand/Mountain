//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ClearActiveDebugSession: ClearActiveDebugSession

impl Struct {
	/// Clears the focused session when it matches `SessionID` and returns the
	/// remaining focused session id.
	pub fn ClearActiveDebugSession(&self, SessionID:&str) -> Option<String> {
		let mut Guard = self.ActiveDebugSessionID.lock();

		if Guard.as_deref() == Some(SessionID) {
			*Guard = None;
		}

		Guard.clone()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
