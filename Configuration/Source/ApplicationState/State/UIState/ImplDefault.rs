//! # LibraryMountain::ApplicationState::State::UIState::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!("window", "[UIState] Initializing default UI state...");

		Self {
			PendingUserInterfaceRequest:Arc::new(Mutex::new(HashMap::new())),
		}
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;
use Common::Error::Common as Error_Common;
use crate::dev_log;
use crate::ApplicationState::State::UIState::Struct;
