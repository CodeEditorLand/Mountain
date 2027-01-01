//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Snapshot: immutable registry snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotTypeType`: ordered map from registry key to a shared
//!   immutable JSON value.
//! - Keys stay in ascending key order, matching the default `BBTreeMap`
//!   iteration order used by `Keys` and `Values`.
//! - Values are `Arc`-shared so a new snapshot shares every untouched entry
//!   with previous snapshots.

/// Immutable registry snapshot keyed by string identifier.
pub type ReactorSnapshotTypeType =
	BBTreeMap<String, std::sync::Arc<serde_json::Value>>;

use bbtree::unsync::BBTreeMap;
