//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Snapshot: immutable marker snapshot
//!
//! ## Contract
//!
//! - Holds the custom documents and status bar items keyed in ascending order.
//! - Values are `Arc`-shared so a new snapshot shares unchanged entries and map
//!   branches with previous snapshots.

/// Immutable marker state snapshot.
#[derive(Clone)]
pub struct Snapshot {

	/// Active custom documents organized by ID.
	pub ActiveCustomDocuments:BBTreeMap<String, Arc<CustomDocumentStateDTO>>,

	/// Active status bar items organized by ID.
	pub ActiveStatusBarItems:BBTreeMap<String, Arc<StatusBarDTO>>,
}

use std::sync::Arc;

use Common::StatusBar::DTO::StatusBarDTORow as StatusBarDTO;

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO;

use bbtree::unsync::BBTreeMap;
