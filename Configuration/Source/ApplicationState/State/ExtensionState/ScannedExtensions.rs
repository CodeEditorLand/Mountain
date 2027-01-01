//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions: scanned extension metadata
//!
//! ## Contract
//!
//! - `ExtensionStateScannedExtensionsRow`: holds scanned extension metadata
//!   keyed by identifier.
//! - `GetAll`/`Get`/`AddOrUpdate`/`Remove`/`Clear`/`Count`/`Contains`: read,
//!   mutate and query the scanned extension map.
//! - `SetAll(<extensions>) -> ()`: replaces every entry with `<extensions>`.
//!
//! ## Storage modes
//!
//! - Default (`not(feature = "ReactorExtensionState")`): `ScannedExtensions` is
//!   the shared `Arc<BBTreeMap<String, ExtensionDescriptionStateDTO>>` mutated
//!   in place; every writer is synchronous.
//! - `ReactorExtensionState`: `ScannedExtensions` is a cheaply cloneable
//!   `Reactor::Handle::Handle`. `Reactor::ScannedExtensionsReactor` solely owns
//!   the table once started and publishes an immutable
//!   `Arc<Reactor::Snapshot::ReactorSnapshotTypeType>` through
//!   `Reactor::Latest` after every write. Reads borrow the latest snapshot with
//!   no mutex and go through the handle's `BBTreeMap`-compatible
//!   `read`/`scan`/`range_cloned`/ `contains_key` facade, so read getters and
//!   read-only callers keep their synchronous signatures and closure shapes.
//!   Writes are typed `Reactor::Command::Command`s sent through the handle's
//!   async write gate.
//! - `Default` never spawns a task: a reactor-mode handle starts with an empty
//!   snapshot and lazily starts its actor on the first write, so
//!   `ScannedExtensions::ExtensionStateScannedExtensionsRow::default()` is
//!   valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorExtensionState` the writers `AddOrUpdate`, `Remove`, `Clear`
//!   and `SetAll` are `async fn`: each sends a typed command to the owning
//!   actor and awaits its reply, sent after the new snapshot is published.
//!   Their default-mode signatures and bodies are unchanged.
//! - All read getters (`GetAll`, `Get`, `Count`, `Contains`) keep their
//!   synchronous signatures in both modes.
//!
//! ## Limits
//!
//! - A missing identifier yields `None`; removing an absent identifier is a
//!   no-op.
//! - In reactor mode `SetAll` replaces the whole table in one published
//!   snapshot (the default removes keys one at a time then inserts); the final
//!   key set is identical. `Clear` drops the whole table in one snapshot.
//! - Reactor-mode snapshots are copy-on-write maps of
//!   `Arc<ExtensionDescriptionStateDTO>`: each single-entry write clones the
//!   key index and shares every unchanged extension DTO with earlier snapshots.

/// Scanned extensions containing discovered extension metadata.
#[cfg(not(feature = "ReactorExtensionState"))]
#[derive(Clone)]
pub struct ExtensionStateScannedExtensionsRow {
	/// Scanned extensions by identifier.
	pub ScannedExtensions: Arc<BBTreeMap<String, ExtensionDescriptionStateDTO>>,
}

/// Scanned extensions containing discovered extension metadata.
///
/// `ReactorExtensionState` mode: `ScannedExtensions` is the handle to the
/// scanned extensions reactor, which owns the table after start. Reads borrow
/// the latest immutable snapshot; writes are typed commands.
#[cfg(feature = "ReactorExtensionState")]
#[derive(Clone)]
pub struct ExtensionStateScannedExtensionsRow {
	/// Handle to the scanned extensions reactor; reads mirror `BBTreeMap` over
	/// the latest immutable snapshot and writes are typed commands.
	pub ScannedExtensions: Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod GetAll;

pub mod Get;

pub mod SetAll;

pub mod AddOrUpdate;

pub mod Remove;

pub mod Clear;

pub mod Count;

pub mod Contains;

/// Per-aggregate scanned extensions reactor (only compiled under
/// `ReactorExtensionState`).
#[cfg(feature = "ReactorExtensionState")]
pub mod Reactor;

#[cfg(not(feature = "ReactorExtensionState"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorExtensionState"))]
use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};
