//! # LibraryMountain::ApplicationState::State::UIState::RemovePendingRequest: RemovePendingRequest

impl Struct {
	/// Removes a pending user interface request by its ID.
	pub fn RemovePendingRequest(
		&self,

		id:&str,
	) -> Option<
		tokio::sync::oneshot::Sender<
			Result<serde_json::Value, Error_Common::Enum>,
		>,
	> {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		dev_log!("window", "[UIState] Pending UI request removed: {}", id);

		guard.remove(id)
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;
use Common::Error::Common as Error_Common;
use crate::dev_log;
use crate::ApplicationState::State::UIState::Struct;
