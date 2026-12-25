//! # LibraryMountain::ApplicationState::State::UIState: pending UI interactions
//!
//! ## Contract
//!
//! - `Struct`: holds `PendingUserInterfaceRequest`, a `Mutex<HashMap<String,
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

/// User interface request state containing pending UI interactions.
#[derive(Clone)]
pub struct Struct {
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

pub mod ImplDefault;

pub mod GetPendingRequests;

pub mod AddPendingRequest;

pub mod RemovePendingRequest;

pub mod ClearAll;

pub mod Count;

pub mod Contains;

use std::{collections::HashMap, sync::Arc};

use parking_lot::Mutex;
use Common::Error::Common as Error_Common;

use crate::dev_log;
