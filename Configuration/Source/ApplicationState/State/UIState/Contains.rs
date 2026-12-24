//! # LibraryMountain::ApplicationState::State::UIState::Contains: Contains

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;
use Common::Error::Common as Error_Common;
use crate::dev_log;
use crate::ApplicationState::State::UIState::Struct;

impl Struct {
	/// Checks if a pending user interface request exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.PendingUserInterfaceRequest.lock().contains_key(id)
	}
}
