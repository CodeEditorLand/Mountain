//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ClearActiveDebugSession: ClearActiveDebugSession

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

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
impl Struct {

	/// Clears the focused session when it matches `SessionID` and returns the
	/// remaining focused session id.
	pub async fn ClearActiveDebugSession(
		&self,

		SessionID:&str,
	) -> Option<String> {
		self.Sessions.ClearActiveSession(SessionID).await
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
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};
