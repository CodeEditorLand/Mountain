//! # LibraryMountain::ApplicationState::State::UIState::Count: Count

impl Struct {
	/// Gets the count of pending user interface requests.
	pub fn Count(&self) -> usize {
		self.PendingUserInterfaceRequest.lock().len()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;
use Common::Error::Common as Error_Common;
use crate::dev_log;
use crate::ApplicationState::State::UIState::Struct;
