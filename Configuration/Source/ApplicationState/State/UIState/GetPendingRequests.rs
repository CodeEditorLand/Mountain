//! # LibraryMountain::ApplicationState::State::UIState::GetPendingRequests: GetPendingRequests

#[cfg(not(feature = "ReactorUIState"))]
impl Struct {

	/// Gets all pending user interface request IDs.
	/// Note: Returns only the IDs since oneshot::Sender cannot be cloned.
	pub fn GetPendingRequests(&self) -> Vec<String> {
		self.PendingUserInterfaceRequest.lock().keys().cloned().collect()
	}
}

#[cfg(feature = "ReactorUIState")]
impl Struct {

	/// Gets all pending user interface request IDs.
	/// Note: Returns only the IDs since oneshot::Sender cannot be cloned.
	///
	/// Reactor mode: synchronous clone of the latest immutable id snapshot,
	/// with no mutex.
	pub fn GetPendingRequests(&self) -> Vec<String> {
		self.PendingUserInterfaceRequest
			.Read(|Ids| Ids.iter().cloned().collect())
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
