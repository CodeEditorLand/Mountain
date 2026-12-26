//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugAdapterHandle: GetDebugAdapterHandle

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Returns the ext-host debug adapter handle for `SessionID`.
	pub fn GetDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.DebugAdapterHandles.read(SessionID, |_, Handle| *Handle)
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Returns the ext-host debug adapter handle for `SessionID`.
	pub fn GetDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.Sessions.Read(|Snapshot| {
			Snapshot.DebugAdapterHandles.get(SessionID).copied()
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
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};
