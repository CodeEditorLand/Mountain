//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Snapshot: immutable extension metadata snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotTypeType`: ordered map from extension id to the stored
//!   metadata `Value`.
//! - Keys stay in ascending identifier order, matching the default `BBTreeMap`
//!   iteration order.
//! - A published snapshot is never mutated again; the actor builds a fresh map
//!   for every write.

/// Immutable extension metadata snapshot keyed by extension id.
pub type ReactorSnapshotTypeType = bbtree::BBTreeMap<String, serde_json::Value>;
