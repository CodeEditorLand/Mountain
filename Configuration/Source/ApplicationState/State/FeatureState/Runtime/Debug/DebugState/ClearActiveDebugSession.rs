//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ClearActiveDebugSession: ClearActiveDebugSession

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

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

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Clears the focused session when it matches `SessionID` and returns the
	/// remaining focused session id.
	pub async fn ClearActiveDebugSession(
		&self,

		SessionID:&str,
	) -> Option<String> {
		self.Sessions.ClearActiveSession(SessionID).await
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
