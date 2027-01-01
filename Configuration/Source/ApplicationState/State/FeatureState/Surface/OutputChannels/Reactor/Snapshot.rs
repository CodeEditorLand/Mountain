//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Snapshot: immutable channel snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotTypeType`: ordered map from channel id to a shared
//!   immutable `OutputChannelStateDTO`.
//! - Keys stay in ascending id order, matching the default `BBTreeMap`
//!   iteration order used to pick the first visible channel.
//! - Values are `Arc`-shared so a new snapshot shares every unchanged channel
//!   with previous snapshots.

/// Immutable output channels snapshot keyed by channel id.
pub type ReactorSnapshotTypeType =
	bbtree::unsync::BBTreeMap<String, std::sync::Arc<OutputChannelStateDTO>>;

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO;
