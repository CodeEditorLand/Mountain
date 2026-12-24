//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetActiveDebugSession: SetActiveDebugSession

impl Struct {
	/// Records `SessionID` as the focused debug session.
	pub fn SetActiveDebugSession(&self, SessionID:Option<String>) {
		*self.ActiveDebugSessionID.lock() = SessionID;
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
