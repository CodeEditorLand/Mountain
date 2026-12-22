//! # LibraryMountain::ApplicationState::State::UIState: pending UI interactions
//!
//! ## Contract
//!
//! - `State`: holds `PendingUserInterfaceRequest`, a `Mutex<HashMap<String,
//!   oneshot::Sender<Result<Value, Error_Common::Enum>>>>` of dialogs and
//!   prompts keyed by request id behind `Arc`.
//! - `GetPendingRequests() -> Vec<String>`: the ids currently awaiting a
//!   response.
//! - `AddPendingRequest(<ID>, <Sender>) -> ()`: stores `<Sender>` under `<ID>`,
//!   replacing any previous sender.
//! - `RemovePendingRequest(<ID>) -> Option<Sender>`: takes the sender out so
//!   the caller can answer the request.
//! - `ClearAll() -> ()`, `Count() -> usize` and `Contains(<ID>) -> bool`:
//!   mutate and report the table.
//! - Refuses an absent `<ID>`: `RemovePendingRequest` returns `None`
//!   (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `GetPendingRequests` returns ids only: `oneshot::Sender` cannot be cloned,
//!   so this type cannot inspect or answer a pending request.
//! - No timeout: an entry stays until removed, cleared or replaced, and a
//!   dropped sender surfaces only when the awaiting receiver polls.

use std::{collections::HashMap, sync::Arc};

use parking_lot::Mutex;

use Common::Error::Common as Error_Common;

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
					Result<serde_json::Value, Error_Common::Enum>,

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
			Result<serde_json::Value, Error_Common::Enum>,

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
		tokio::sync::oneshot::Sender<
			Result<serde_json::Value, Error_Common::Enum>,

		>,

	> {
		let mut guard = self.PendingUserInterfaceRequest.lock();

		dev_log!("window", "[UIState] Pending UI request removed: {}", id);

		guard.remove(id)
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
