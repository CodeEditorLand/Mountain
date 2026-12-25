//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugSession: GetDebugSession

impl Struct {
	/// Resolves an active session by id, returning a clone of the entry.
	pub fn GetDebugSession(&self, SessionID:&str) -> Option<DebugSessionEntry> {
		self.DebugSessions.read(SessionID, |_, Session| Session.clone())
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
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugSessionEntry::Struct as DebugSessionEntry,
		DebugState::Struct,
	},
	dev_log,
};
