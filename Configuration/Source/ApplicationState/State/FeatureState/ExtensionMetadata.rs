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
//! - `MUST` keep the store process-local, keyed by extension id, in a
//!   `OnceLock` behind a mutex.
//!
//! ## Limits
//!
//! - Nothing is persisted to disk: the extension scanner owns no memento or
//!   file for `pinned`, `preRelease`, `publisherId`, `uuid` or
//!   `installedTimestamp`, so every override is lost when the host exits.
//! - Merging is shallow: a nested object replaces the stored one whole.

use std::sync::OnceLock;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;

mod ExtensionMetadataStore;
mod Store;
pub mod Merge;
pub mod Get;
pub mod Remove;
pub mod Clear;

pub(crate) use Clear::Fn as Clear;
pub(crate) use Get::Fn as Get;
pub(crate) use Merge::Fn as Merge;
pub(crate) use Remove::Fn as Remove;
