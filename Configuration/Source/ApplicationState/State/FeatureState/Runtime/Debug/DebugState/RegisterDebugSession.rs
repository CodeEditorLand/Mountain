//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugSession: RegisterDebugSession

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Records an active debug session. Replaces any prior entry under the
	/// same `SessionID` (defensive: shouldn't happen since IDs are uuids).
	pub fn RegisterDebugSession(
		&self,

		Entry:DebugSessionEntry,
	) -> Result<(), String> {
		let SessionID = Entry.SessionID.clone();

		let _ = self.DebugSessions.insert(SessionID.clone(), Entry);

		*self.ActiveDebugSessionID.lock() = Some(SessionID);

		*self.ActiveStackItem.lock() = None;

		Ok(())
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Records an active debug session. Replaces any prior entry under the
	/// same `SessionID` (defensive: shouldn't happen since IDs are uuids).
	pub async fn RegisterDebugSession(
		&self,

		Entry:DebugSessionEntry,
	) -> Result<(), String> {
		self.Sessions.RegisterSession(Entry).await;

		Ok(())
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
