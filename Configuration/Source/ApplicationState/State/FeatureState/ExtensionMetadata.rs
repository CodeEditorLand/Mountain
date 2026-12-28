//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata: process-local extension metadata overrides
//!
//! ## Contract
//!
//! - `Merge(<id>, <metadata>) -> Value`: merges every field of the metadata
//!   object into the stored object for the extension id (creating the entry
//!   when missing) and returns the merged object.
//! - `Get(<id>) -> Option<Value>`: returns the stored metadata object for the
//!   extension id, if any.
//! - `Remove(<id>) -> bool`: drops the stored metadata object for the extension
//!   id, returning whether an entry existed.
//! - `Clear() -> usize`: drops every stored metadata object, returning how many
//!   entries were removed.
//! - `MUST` keep the store process-local, keyed by extension id. The default
//!   build keeps it in a `OnceLock` behind a mutex.
//! - `ReactorExtensionMetadata` (opt-in) keeps the same process-global
//!   semantics through one shared `Reactor::Handle`: the actor solely owns the
//!   metadata map and publishes immutable `Latest<Arc<Snapshot>>` snapshots.
//!   `Get` stays synchronous (snapshot read); `Merge`, `Remove` and `Clear`
//!   become async typed commands.
//!
//! ## Limits
//!
//! - Nothing is persisted to disk: the extension scanner owns no memento or
//!   file for `pinned`, `preRelease`, `publisherId`, `uuid` or
//!   `installedTimestamp`, so every override is lost when the host exits.
//! - Merging is shallow: a nested object replaces the stored one whole.

mod ExtensionMetadataStore;

mod Store;

#[cfg(feature = "ReactorExtensionMetadata")]
pub mod Reactor;

pub mod Merge;

pub mod Get;

pub mod Remove;

pub mod Clear;

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

pub(crate) use Clear::Fn as Clear;

pub(crate) use Get::Fn as Get;

pub(crate) use Merge::Fn as Merge;

pub(crate) use Remove::Fn as Remove;

/// Serializes tests and conformance checks that mutate or clear the
/// process-global metadata store.
#[cfg(any(
	test,
	all(feature = "ReactorConformance", feature = "ReactorExtensionMetadata")
))]
pub(crate) fn TestGuard() -> parking_lot::MutexGuard<'static, ()> {
	static LOCK:parking_lot::Mutex<()> = parking_lot::Mutex::new(());

	LOCK.lock()
}
