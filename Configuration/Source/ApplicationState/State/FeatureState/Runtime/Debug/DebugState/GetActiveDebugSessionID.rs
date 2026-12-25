//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetActiveDebugSessionID: GetActiveDebugSessionID

impl Struct {
	/// Returns the focused debug session id, if one is recorded.
	pub fn GetActiveDebugSessionID(&self) -> Option<String> {
		self.ActiveDebugSessionID.lock().clone()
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
