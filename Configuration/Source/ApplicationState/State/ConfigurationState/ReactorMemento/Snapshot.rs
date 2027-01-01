//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Snapshot: immutable memento snapshot
//!
//! ## Contract
//!
//! - `ReactorMementoSnapshotType`: ordered map from memento key to stored
//!   `serde_json::Value`.
//! - Keys stay in ascending order, matching the default `BBTreeMap` iteration
//!   order.
//! - A published snapshot is never mutated again; the actor builds a fresh map
//!   for every write.

/// Immutable memento snapshot keyed by storage key.
pub type ReactorMementoSnapshotType =
	bbtree::BBTreeMap<String, serde_json::Value>;
