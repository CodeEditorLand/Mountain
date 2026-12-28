//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::UnregisterDebugAdapterHandle: UnregisterDebugAdapterHandle

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Removes the ext-host debug adapter handle for `SessionID`.
	pub fn UnregisterDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.DebugAdapterHandles.remove(SessionID)
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Removes the ext-host debug adapter handle for `SessionID`.
	pub async fn UnregisterDebugAdapterHandle(
		&self,

		SessionID:&str,
	) -> Option<u32> {
		self.Sessions.UnregisterAdapterHandle(SessionID).await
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
