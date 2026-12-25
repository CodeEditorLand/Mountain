//! # LibraryMountain::ApplicationState::State::UIState::ClearAll: ClearAll

impl Struct {
	/// Clears all pending user interface requests.
	pub fn ClearAll(&self) {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		guard.clear();

		dev_log!("window", "[UIState] All pending UI requests cleared");
	}
}

use std::{collections::HashMap, sync::Arc};

use parking_lot::Mutex;
use Common::Error::Common as Error_Common;

use crate::{ApplicationState::State::UIState::Struct, dev_log};
