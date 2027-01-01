//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugSession: GetDebugSession

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {
	/// Resolves an active session by id, returning a clone of the entry.
	pub fn GetDebugSession(
		&self,

		SessionID: &str,
	) -> Option<DebugSessionEntry> {
		self.DebugSessions.read(SessionID, |_, Session| Session.clone())
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {
	/// Resolves an active session by id, returning a clone of the entry.
	pub fn GetDebugSession(
		&self,

		SessionID: &str,
	) -> Option<DebugSessionEntry> {
		self.Sessions
			.Read(|Snapshot| Snapshot.DebugSessions.get(SessionID).cloned())
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
