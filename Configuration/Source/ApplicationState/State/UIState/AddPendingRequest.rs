//! # LibraryMountain::ApplicationState::State::UIState::AddPendingRequest: AddPendingRequest

impl Struct {
	/// Adds a pending user interface request.
	pub fn AddPendingRequest(
		&self,

		id:String,

		sender:tokio::sync::oneshot::Sender<
			Result<serde_json::Value, Error_Common::Enum>,
		>,
	) {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		guard.insert(id, sender);

		dev_log!("window", "[UIState] Pending UI request added");
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;
use Common::Error::Common as Error_Common;
use crate::dev_log;
use crate::ApplicationState::State::UIState::Struct;
