//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetActiveDebugSessionID: GetActiveDebugSessionID

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Returns the focused debug session id, if one is recorded.
	pub fn GetActiveDebugSessionID(&self) -> Option<String> {
		self.ActiveDebugSessionID.lock().clone()
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Returns the focused debug session id, if one is recorded.
	pub fn GetActiveDebugSessionID(&self) -> Option<String> {
		self.Sessions.Read(|Snapshot| Snapshot.ActiveDebugSessionID.clone())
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
