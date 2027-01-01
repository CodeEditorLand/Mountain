//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents: open document state
//!
//! ## Contract
//!
//! - `EditorDocuments`: holds `DocumentStateDTO` values keyed by URI.
//! - `GetAll`/`Get`/`AddOrUpdate`/`Remove`/`Clear`/`Count`/`Contains`/
//!   `GetURIs`: read, mutate and query the open document map.
//! - Two storage modes share the same public read surface:
//!   - Default (`not(feature = "ReactorDocuments")`): the map is an
//!     `Arc<BBTreeMap<String, DocumentStateDTO>>` mutated in place through
//!     `BBTreeMap`'s interior mutability; every writer is synchronous.
//!   - `ReactorDocuments`: the map is owned by a typed document reactor
//!     (`Reactor::DocumentReactor::DocumentReactor`) reached through a cheaply
//!     cloneable handle (`Reactor::Handle::Handle`). There is no shared mutable
//!     map in this path. Reads borrow the latest immutable
//!     `Arc<BBTreeMap<String, DocumentStateDTO>>` snapshot from
//!     `Reactor::Latest` with no lock; writes are typed `AddOrUpdate`, `Remove`
//!     and `Clear` commands sent to the owning actor, which mutates its owned
//!     map, publishes a new immutable snapshot and then replies.
//! - `Default` never spawns a task: the reactor-mode handle starts with an
//!   empty map snapshot and lazily starts its actor on the first async write,
//!   so `Documents::default()` is valid outside a Tokio runtime. The actor is
//!   the sole mutator of its map after start; its initial state is the handle's
//!   snapshot at start.
//! - `GetAll`, `Get`, `GetURIs`, `Count` and `Contains` stay synchronous in
//!   both modes and clone values out of the current snapshot. `GetURIs` keeps
//!   the map's key ordering.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorDocuments` the writers `AddOrUpdate`, `Remove` and `Clear`
//!   are `async fn`: each awaits its actor's reply after the new snapshot is
//!   published. Their default-mode signatures and bodies are unchanged.
//! - The direct `OpenDocuments` field in reactor mode is the handle, whose
//!   `read`, `scan` and `contains_key` are synchronous snapshot reads and whose
//!   `update`, `insert`, `remove` and `clear` are async typed writes. Direct
//!   field callers are adapted with cfg branches only where needed.
//! - All getters keep their signatures in both modes.
//!
//! ## Limits
//!
//! - A missing URI yields `None`; removing an absent URI is a no-op.
//! - Reactor mode starts at most one actor task, on the first async write; a
//!   state that is only read never starts a task. Snapshots are whole-map
//!   immutable values, so each write publishes a new map rather than mutating
//!   readers' snapshot.

/// Open documents state containing documents by URI.
#[derive(Clone)]
pub struct EditorDocuments {
	/// Open documents organized by URI.
	///
	/// Default mode: shared map mutated through interior mutability.
	/// `ReactorDocuments`: handle to the document reactor.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub OpenDocuments: Arc<BBTreeMap<String, DocumentStateDTO>>,

	/// Open documents organized by URI.
	///
	/// `ReactorDocuments` mode: handle reading the document reactor's latest
	/// immutable snapshot and sending it typed write commands.
	#[cfg(feature = "ReactorDocuments")]
	pub OpenDocuments: Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod GetAll;

pub mod Get;

pub mod AddOrUpdate;

pub mod Remove;

pub mod Clear;

pub mod Count;

pub mod Contains;

pub mod GetURIs;

/// Typed open-document reactor (only compiled under `ReactorDocuments`).
#[cfg(feature = "ReactorDocuments")]
pub mod Reactor;

#[cfg(test)]
mod Test;

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	dev_log,
};
