//! # LibraryMountain::ApplicationState::State::UIState::GetPendingRequests: GetPendingRequests

impl Struct {
	/// Gets all pending user interface request IDs.
	/// Note: Returns only the IDs since oneshot::Sender cannot be cloned.
	pub fn GetPendingRequests(&self) -> Vec<String> {
		self.PendingUserInterfaceRequest.lock().keys().cloned().collect()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;
use Common::Error::Common as Error_Common;
use crate::dev_log;
use crate::ApplicationState::State::UIState::Struct;
