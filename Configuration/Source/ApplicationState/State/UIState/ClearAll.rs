//! # LibraryMountain::ApplicationState::State::UIState::ClearAll: ClearAll

#[cfg(not(feature = "ReactorUIState"))]
impl Struct {

	/// Clears all pending user interface requests.
	pub fn ClearAll(&self) {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		guard.clear();

		dev_log!("window", "[UIState] All pending UI requests cleared");
	}
}

#[cfg(feature = "ReactorUIState")]
impl Struct {

	/// Clears all pending user interface requests.
	///
	/// # Reactor mode
	///
	/// Under `ReactorUIState` this is an `async fn`: it sends a typed
	/// `ClearAll` command to the owning UIState reactor and awaits the reply
	/// sent after the actor has dropped every pending sender and published an
	/// empty id snapshot. The default-mode signature is the synchronous locked
	/// clear.
	pub async fn ClearAll(&self) {
		self.PendingUserInterfaceRequest.ClearAll().await;

		dev_log!("window", "[UIState] All pending UI requests cleared");
	}
}

#[cfg(not(feature = "ReactorUIState"))]
use std::{collections::HashMap, sync::Arc};

#[cfg(not(feature = "ReactorUIState"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorUIState"))]
use Common::Error::Common as Error_Common;

use crate::{ApplicationState::State::UIState::Struct, dev_log};
