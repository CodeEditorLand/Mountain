//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RemoveBreakpoints: RemoveBreakpoints

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Removes breakpoints by id. IDs not present are silently skipped.
	pub fn RemoveBreakpoints(&self, IDs:&[String]) {
		for ID in IDs {
			self.Breakpoints.remove(ID.as_str());
		}
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Removes breakpoints by id. IDs not present are silently skipped.
	pub async fn RemoveBreakpoints(&self, IDs:&[String]) {
		self.Sessions.RemoveBreakpoints(IDs.to_vec()).await;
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
