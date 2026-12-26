//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Snapshot: immutable marker snapshot
//!
//! ## Contract
//!
//! - Holds the custom documents, status bar items, SCM providers, groups and
//!   resources keyed in ascending order, plus the next SCM provider handle
//!   (starts at 1) and the active provider (0 = none).
//! - Values are `Arc`-shared so a new snapshot shares unchanged entries and map
//!   branches with previous snapshots.

/// Immutable marker state snapshot.
#[derive(Clone)]
pub struct Snapshot {

	/// Active custom documents organized by ID.
	pub ActiveCustomDocuments:BTreeMap<String, Arc<CustomDocumentStateDTO>>,

	/// Active status bar items organized by ID.
	pub ActiveStatusBarItems:BTreeMap<String, Arc<StatusBarDTO>>,

	/// SCM providers organized by handle.
	pub SourceControlManagementProviders:BTreeMap<u64, Arc<Provider::Struct>>,

	/// SCM groups organized by provider handle and group ID.
	pub SourceControlManagementGroups:
		BTreeMap<u64, Arc<HashMap<String, Group::Struct>>>,

	/// SCM resources organized by provider handle and group ID.
	pub SourceControlManagementResources:
		BTreeMap<u64, Arc<HashMap<String, Vec<Resource::Struct>>>>,

	/// Counter for generating unique SCM provider handles.
	pub NextSourceControlManagementProviderHandle:u32,

	/// Handle of the currently active SCM provider (0 = none selected).
	pub ActiveSourceControlManagementProvider:u32,
}

use std::{
	collections::{BTreeMap, HashMap},
	sync::Arc,
};

use Common::{
	SourceControlManagement::DTO::{Group, Provider, Resource},
	StatusBar::DTO::Struct as StatusBarDTO,
};

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;
