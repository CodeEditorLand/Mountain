//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugSessions: GetAllDebugSessions

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Snapshot of all active sessions. Used by diagnostic dev_log surfaces
	/// and the reverse-RPC dispatch when no session-id is supplied.
	pub fn GetAllDebugSessions(&self) -> HashMap<String, DebugSessionEntry> {
		self.DebugSessions.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Snapshot of all active sessions. Used by diagnostic dev_log surfaces
	/// and the reverse-RPC dispatch when no session-id is supplied.
	pub fn GetAllDebugSessions(&self) -> HashMap<String, DebugSessionEntry> {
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
