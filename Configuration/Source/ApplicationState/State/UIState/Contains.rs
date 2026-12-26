//! # LibraryMountain::ApplicationState::State::UIState::Contains: Contains

#[cfg(not(feature = "ReactorUIState"))]
impl Struct {

	/// Checks if a pending user interface request exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.PendingUserInterfaceRequest.lock().contains_key(id)
	}
}

#[cfg(feature = "ReactorUIState")]
impl Struct {

	/// Checks if a pending user interface request exists.
	///
	/// Reactor mode: synchronous lookup in the latest immutable id snapshot,
	/// with no mutex.
	pub fn Contains(&self, id:&str) -> bool {
		self.PendingUserInterfaceRequest.Read(|Ids| Ids.contains(id))
	}
}

#[cfg(not(feature = "ReactorUIState"))]
use std::{collections::HashMap, sync::Arc};

#[cfg(not(feature = "ReactorUIState"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorUIState"))]
use Common::Error::Common as Error_Common;

use crate::ApplicationState::State::UIState::Struct;

#[cfg(not(feature = "ReactorUIState"))]
use crate::dev_log;
