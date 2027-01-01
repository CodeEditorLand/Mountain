//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Snapshot: immutable scanned-extension snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotTypeType`: ordered map from extension identifier to a shared immutable
//!   `ExtensionDescriptionStateDTO`.
//! - Keys stay in ascending identifier order, matching the default `BBTreeMap`
//!   iteration order used by `GetAll`, `Count` and scanned-extension scans.
//! - Values are `Arc`-shared so a new snapshot shares every unchanged extension
//!   with previous snapshots.

/// Immutable scanned extensions snapshot keyed by identifier.
pub type ReactorSnapshotTypeType = BBTreeMap<
	String,

	std::sync::Arc<ExtensionDescriptionStateDTO>,

>;

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO;

use bbtree::unsync::BBTreeMap;
