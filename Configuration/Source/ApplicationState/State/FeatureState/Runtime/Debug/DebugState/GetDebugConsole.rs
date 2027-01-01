//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugConsole: GetDebugConsole

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {
	/// Returns the debug console snapshot recorded for `SessionID`.
	pub fn GetDebugConsole(
		&self,

		SessionID: &str,
	) -> Option<serde_json::Value> {
		self.DebugConsoles.read(SessionID, |_, Entry| Entry.clone())
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {
	/// Returns the debug console snapshot recorded for `SessionID`.
	pub fn GetDebugConsole(
		&self,

		SessionID: &str,
	) -> Option<serde_json::Value> {
		self.Sessions
			.Read(|Snapshot| Snapshot.DebugConsoles.get(SessionID).cloned())
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};
