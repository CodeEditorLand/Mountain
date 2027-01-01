//! # LibraryMountain::ApplicationState::State::UIState: pending UI interactions
//!
//! ## Contract
//!
//! - `StateUIState`: holds `PendingUserInterfaceRequest`, a map of dialogs and
//!   prompts keyed by request id. Two storage modes share the same public read
//!   surface:
//!   - Default (`not(feature = "ReactorUIState")`): an
//!     `Arc<Mutex<BBTreeMap<String, oneshot::Sender<Result<Value,
//!     Error_Common::Enum>>>>>` mutated under a `parking_lot::Mutex`; every
//!     method is synchronous.
//!   - `ReactorUIState`: the pending request map (and every oneshot sender in
//!     it) is owned by one typed reactor
//!     (`Reactor::UIStateReactor::UIStateReactor`) and reached through a
//!     cheaply cloneable handle (`Reactor::Handle::Handle`). There is no
//!     `Arc<Mutex<BBTreeMap<...>>>` in this path. `AddPendingRequest`,
//!     `RemovePendingRequest` and `ClearAll` are `async fn` typed commands sent
//!     to the owning actor; `Count`, `Contains` and `GetPendingRequests` stay
//!     synchronous and read an immutable snapshot of pending ids from
//!     `Reactor::Latest` with no mutex.
//! - `Default` never spawns a task: a reactor-mode handle starts with an empty
//!   id snapshot and lazily starts its actor on the first async write, so
//!   `UIState::default()` is valid outside a Tokio runtime. The actor is the
//!   sole owner of the pending senders after start.
//! - `GetPendingRequests() -> Vec<String>`: the ids currently awaiting a
//!   response.
//! - `AddPendingRequest(<ID>, <Sender>) -> ()`: stores `<Sender>` under `<ID>`,
//!   replacing any previous sender (the replaced sender is dropped).
//! - `RemovePendingRequest(<ID>) -> Option<Sender>`: takes the sender out so
//!   the caller can answer the request.
//! - `ClearAll() -> ()`, `Count() -> usize` and `Contains(<ID>) -> bool`:
//!   mutate and report the table.
//! - Refuses an absent `<ID>`: `RemovePendingRequest` returns `None`
//!   (mechanism: `Option`).
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorUIState` the writers `AddPendingRequest`,
//!   `RemovePendingRequest` and `ClearAll` are `async fn`: each awaits its
//!   actor's reply sent after the new id snapshot is published. Their
//!   default-mode signatures and bodies are unchanged. Direct callers in
//!   Mountain are adapted with `#[cfg]` branches.
//! - All readers (`GetPendingRequests`, `Count`, `Contains`) keep their
//!   synchronous signatures in both modes.
//!
//! ## Limits
//!
//! - `GetPendingRequests` returns ids only: `oneshot::Sender` cannot be cloned,
//!   so this type cannot inspect or answer a pending request.
//! - No timeout: an entry stays until removed, cleared or replaced, and a
//!   dropped sender surfaces only when the awaiting receiver polls.
//! - Reactor mode starts one Tokio task at most, on the first async write; a
//!   state that is only queried never starts a task.

/// User interface request state containing pending UI interactions.
#[derive(Clone)]
pub struct StateUIState {

	/// Pending user interface request organized by request ID.
	/// Each request has a oneshot sender for sending the response back.
	#[cfg(not(feature = "ReactorUIState"))]
	pub PendingUserInterfaceRequest: Arc<
		Mutex<
			bbtree::unsync::BBTreeMap<
				String,

				tokio::sync::oneshot::Sender<
					Result<serde_json::Value, Error_Common::ErrorCommon>,

				>,

			>,

		>,

	>,

	/// Pending user interface request organized by request ID.
	///
	/// `ReactorUIState` mode: handle to the typed UIState reactor that owns
	/// the pending senders. Reads borrow the latest immutable snapshot of
	/// pending ids; writes are typed commands sent to the owning actor.
	#[cfg(feature = "ReactorUIState")]
	pub PendingUserInterfaceRequest:Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod GetPendingRequests;

pub mod AddPendingRequest;

pub mod RemovePendingRequest;

pub mod ClearAll;

pub mod Count;

pub mod Contains;

/// Typed pending-request reactor (only compiled under `ReactorUIState`).
#[cfg(feature = "ReactorUIState")]
pub mod Reactor;

#[cfg(all(test, not(feature = "ReactorUIState")))]
mod Test;

#[cfg(not(feature = "ReactorUIState"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorUIState"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorUIState"))]
use Common::Error::Common as Error_Common;

#[cfg(not(feature = "ReactorUIState"))]
use crate::dev_log;
