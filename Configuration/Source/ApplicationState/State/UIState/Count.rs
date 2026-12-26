//! # LibraryMountain::ApplicationState::State::UIState::Count: Count

#[cfg(not(feature = "ReactorUIState"))]
impl Struct {

	/// Gets the count of pending user interface requests.
	pub fn Count(&self) -> usize {
		self.PendingUserInterfaceRequest.lock().len()
	}
}

#[cfg(feature = "ReactorUIState")]
impl Struct {

	/// Gets the count of pending user interface requests.
	///
	/// Reactor mode: synchronous read of the latest immutable id snapshot,
	/// with no mutex.
	pub fn Count(&self) -> usize {
		self.PendingUserInterfaceRequest.Read(|Ids| Ids.len())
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
