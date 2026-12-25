//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetActiveDebugSession: SetActiveDebugSession

impl Struct {
	/// Records `SessionID` as the focused debug session.
	pub fn SetActiveDebugSession(&self, SessionID:Option<String>) {
		*self.ActiveDebugSessionID.lock() = SessionID;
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
