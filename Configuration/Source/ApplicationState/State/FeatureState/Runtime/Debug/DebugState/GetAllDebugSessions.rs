//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugSessions: GetAllDebugSessions

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Snapshot of all active sessions. Used by diagnostic dev_log surfaces
	/// and the reverse-RPC dispatch when no session-id is supplied.
	pub fn GetAllDebugSessions(&self) -> BBTreeMap<String, DebugSessionEntry> {
		self.DebugSessions.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Snapshot of all active sessions. Used by diagnostic dev_log surfaces
	/// and the reverse-RPC dispatch when no session-id is supplied.
	pub fn GetAllDebugSessions(&self) -> BBTreeMap<String, DebugSessionEntry> {
		self.Sessions.Read(|Snapshot| {
			Snapshot
				.DebugSessions
				.iter()
				.map(|(SessionID, Session)| {
					(SessionID.clone(), Session.clone())
				})
				.collect()
		})
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use bbtree::unsync::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
