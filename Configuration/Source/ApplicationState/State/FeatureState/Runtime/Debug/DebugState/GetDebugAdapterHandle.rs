//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugAdapterHandle: GetDebugAdapterHandle

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Returns the ext-host debug adapter handle for `SessionID`.
	pub fn GetDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.DebugAdapterHandles.read(SessionID, |_, Handle| *Handle)
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Returns the ext-host debug adapter handle for `SessionID`.
	pub fn GetDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.Sessions.Read(|Snapshot| {
			Snapshot.DebugAdapterHandles.get(SessionID).copied()
		})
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
