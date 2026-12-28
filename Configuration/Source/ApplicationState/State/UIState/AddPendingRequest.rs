//! # LibraryMountain::ApplicationState::State::UIState::AddPendingRequest: AddPendingRequest

#[cfg(not(feature = "ReactorUIState"))]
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

#[cfg(feature = "ReactorUIState")]
impl Struct {

	/// Adds a pending user interface request.
	///
	/// # Reactor mode
	///
	/// Under `ReactorUIState` this is an `async fn`: it transfers `sender` to
	/// the owning UIState reactor through a typed `Add` command and awaits the
	/// reply sent after the new id snapshot is published. Adding an existing
	/// id replaces and drops the previous sender. The default-mode signature
	/// is the synchronous locked insert.
	pub async fn AddPendingRequest(
		&self,

		id:String,

		sender:tokio::sync::oneshot::Sender<
			Result<serde_json::Value, Error_Common::Enum>,

		>,
	) {
		self.PendingUserInterfaceRequest.Add(id, sender).await;

		dev_log!("window", "[UIState] Pending UI request added");
	}
}

#[cfg(not(feature = "ReactorUIState"))]
use std::{collections::HashMap, sync::Arc};

#[cfg(not(feature = "ReactorUIState"))]
use parking_lot::Mutex;

use Common::Error::Common as Error_Common;

use crate::{ApplicationState::State::UIState::Struct, dev_log};
