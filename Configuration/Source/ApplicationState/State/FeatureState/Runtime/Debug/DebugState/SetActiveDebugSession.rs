//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetActiveDebugSession: SetActiveDebugSession

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Records `SessionID` as the focused debug session.
	pub fn SetActiveDebugSession(&self, SessionID:Option<String>) {
		*self.ActiveDebugSessionID.lock() = SessionID;
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Records `SessionID` as the focused debug session.
	pub async fn SetActiveDebugSession(&self, SessionID:Option<String>) {
		self.Sessions.SetActiveSession(SessionID).await;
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
