//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Snapshot: immutable diagnostics snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotTypeType`: ordered map from owner to a shared resource map, from resource URI
//!   to a shared marker list. Keys stay in ascending order, matching the
//!   default `BBTreeMap` key order.
//! - Values are `Arc`-shared so a new snapshot shares unchanged owners,
//!   resources and marker lists with previous snapshots.

/// Immutable diagnostics snapshot keyed by owner then resource URI.
pub type ReactorSnapshotTypeType = bbtree::unsync::BBTreeMap<
	String,

	std::sync::Arc<
		bbtree::unsync::BBTreeMap<String, std::sync::Arc<Vec<MarkerDataDTO>>>,

	>,

>;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;
