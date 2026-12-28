//! # LibraryMountain::ApplicationState::State::UIState::RemovePendingRequest: RemovePendingRequest

#[cfg(not(feature = "ReactorUIState"))]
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

#[cfg(feature = "ReactorUIState")]
impl Struct {

	/// Removes a pending user interface request by its ID.
	///
	/// # Reactor mode
	///
	/// Under `ReactorUIState` this is an `async fn`: it sends a typed `Remove`
	/// command to the owning UIState reactor and awaits the reply carrying the
	/// removed sender (or `None` when the id is absent). The default-mode
	/// signature is the synchronous locked take.
	pub async fn RemovePendingRequest(
		&self,

		id:&str,
	) -> Option<
		tokio::sync::oneshot::Sender<
			Result<serde_json::Value, Error_Common::Enum>,

		>,

	> {
		dev_log!("window", "[UIState] Pending UI request removed: {}", id);

		self.PendingUserInterfaceRequest.Remove(id).await
	}
}

#[cfg(not(feature = "ReactorUIState"))]
use std::{collections::HashMap, sync::Arc};

#[cfg(not(feature = "ReactorUIState"))]
use parking_lot::Mutex;

use Common::Error::Common as Error_Common;

use crate::{ApplicationState::State::UIState::Struct, dev_log};
