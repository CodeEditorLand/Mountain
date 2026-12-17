//! # Mountain::ApplicationState::State::UIState: pending UI interactions
//!
//! ## What this is
//!
//! Pending UI request state: a `Mutex<HashMap<String, oneshot::Sender<…>>>` of
//! dialogs/prompts keyed by request id with `GetPendingRequests`,
//! `AddPendingRequest`, `RemovePendingRequest`, `ClearAll`, `Count` and
//! `Contains`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: removing an absent id yields `None`.

use std::{collections::HashMap, sync::Arc};

use parking_lot::Mutex;
use CommonLibrary::Error::Common;

use crate::dev_log;

/// User interface request state containing pending UI interactions.
#[derive(Clone)]
pub struct State {
	/// Pending user interface request organized by request ID.
	/// Each request has a oneshot sender for sending the response back.
	pub PendingUserInterfaceRequest: Arc<
		Mutex<
			HashMap<
				String,
				tokio::sync::oneshot::Sender<
					Result<serde_json::Value, Common::Enum>,
				>,
			>,
		>,
	>,
}

impl Default for State {
	fn default() -> Self {
		dev_log!("window", "[UIState] Initializing default UI state...");

		Self {
			PendingUserInterfaceRequest:Arc::new(Mutex::new(HashMap::new())),
		}
	}
}

impl State {
	/// Gets all pending user interface request IDs.
	/// Note: Returns only the IDs since oneshot::Sender cannot be cloned.
	pub fn GetPendingRequests(&self) -> Vec<String> {
		self.PendingUserInterfaceRequest.lock().keys().cloned().collect()
	}

	/// Adds a pending user interface request.
	pub fn AddPendingRequest(
		&self,

		id:String,

		sender:tokio::sync::oneshot::Sender<
			Result<serde_json::Value, Common::Enum>,
		>,
	) {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		guard.insert(id, sender);

		dev_log!("window", "[UIState] Pending UI request added");
	}

	/// Removes a pending user interface request by its ID.
	pub fn RemovePendingRequest(
		&self,

		id:&str,
	) -> Option<
		tokio::sync::oneshot::Sender<Result<serde_json::Value, Common::Enum>>,
	> {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		let sender = guard.remove(id);

		dev_log!("window", "[UIState] Pending UI request removed: {}", id);

		sender
	}

	/// Clears all pending user interface requests.
	pub fn ClearAll(&self) {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		guard.clear();

		dev_log!("window", "[UIState] All pending UI requests cleared");
	}

	/// Gets the count of pending user interface requests.
	pub fn Count(&self) -> usize {
		self.PendingUserInterfaceRequest.lock().len()
	}

	/// Checks if a pending user interface request exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.PendingUserInterfaceRequest.lock().contains_key(id)
	}
}
