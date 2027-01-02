//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Snapshot: immutable terminal registry snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotRowType`: immutable view of the complete terminal registry
//!   published by `TerminalRegistryReactor` through `Reactor::Latest`.
//! - `ActiveTerminals`: ordered map from terminal id to an `Arc`-shared
//!   `TerminalStateDTO`. Keys stay in ascending id order, matching the default
//!   `BBTreeMap` iteration order.
//! - `RevivedIDMap`, `AutoReplies` and `NextTerminalIdentifier`: immutable
//!   copies of the revived-id map, session-wide auto-reply rules and the next
//!   identifier counter at the time of publication.
//! - Values are `Arc`-shared so a new snapshot shares every unchanged terminal
//!   with previous snapshots; a touched terminal's DTO is cloned once per
//!   publish so readers never observe a partially mutated terminal.
//!
//! ## Limits
//!
//! - Every write publishes a new snapshot by cloning the maps and rule vector;
//!   cloning a DTO copies its owned fields (`PendingOutput` included) while its
//!   runtime handles stay shared through `Arc`.

/// Immutable terminal registry snapshot published to readers.
#[derive(Clone)]
pub struct ReactorSnapshotRowType {
	/// Active terminals organized by id.
	pub ActiveTerminals: BBTreeMap<u64, Arc<TerminalStateDTO>>,

	/// Map from old (pre-reload) terminal id to newly assigned id.
	pub RevivedIDMap: BBTreeMap<u64, u64>,

	/// Auto-reply rules installed via `localPty:installAutoReply`.
	pub AutoReplies: Vec<AutoReplyRule>,

	/// Counter for generating unique terminal identifiers.
	pub NextTerminalIdentifier: u64,
}

impl ReactorSnapshotRowType {
	/// Creates the initial empty registry snapshot with the identifier counter
	/// starting at 1, matching `TerminalState::default()`.
	pub fn new() -> Self {
		Self {
			ActiveTerminals: BBTreeMap::new(),

			RevivedIDMap: BBTreeMap::new(),

			AutoReplies: Vec::new(),

			NextTerminalIdentifier: 1,
		}
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule,
};
