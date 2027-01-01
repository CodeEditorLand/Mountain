//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Snapshot: immutable tree view snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotTypeType`: ordered map from view id to a shared immutable
//!   `TreeViewStateDTO`.
//! - Keys stay in ascending id order, matching the default `BBTreeMap`
//!   iteration order.
//! - Values are `Arc`-shared so a new snapshot shares every unchanged view with
//!   previous snapshots.

/// Immutable active tree views snapshot keyed by view id.
pub type ReactorSnapshotTypeType =
	bbtree::unsync::BBTreeMap<String, std::sync::Arc<TreeViewStateDTO>>;

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO;
