//! # Mountain::ApplicationState::State::FeatureState::Markers
//!
//! ## What this is
//!
//! Marker-related state: `BBTreeMap`s for custom documents, status bar items,
//! SCM providers, groups and resources, plus atomic `AtomicU32` counters for
//! the next SCM provider handle (starts at 1) and the active provider (0 =
//! none), with get/add/remove helpers.
//!
//! ## What it refuses
//!
//! - Nothing at this level: a missing id yields `None`.

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;
use CommonLibrary::{
	SourceControlManagement::DTO::{Group, Provider, Resource},
	StatusBar::DTO::Struct,
};

use crate::{
	ApplicationState::DTO::CustomDocumentStateDTO::CustomDocumentStateDTO,
	dev_log,
};

/// Marker-related state containing custom documents, status bar, and SCM state.
#[derive(Clone)]
pub struct MarkerState {
	/// Active custom documents organized by ID.
	pub ActiveCustomDocuments:Arc<BBTreeMap<String, CustomDocumentStateDTO>>,

	/// Active status bar items organized by ID.
	pub ActiveStatusBarItems:Arc<BBTreeMap<String, Struct>>,

	/// SCM providers organized by handle (handles are `u32`; the map key is
	/// `u64` because a thread-shared `BBTreeMap` needs a key with an inline
	/// key and only 64- and 128-bit integers have one).
	pub SourceControlManagementProviders:Arc<BBTreeMap<u64, Provider::Struct>>,

	/// SCM groups organized by provider handle and group ID.
	pub SourceControlManagementGroups:
		Arc<BBTreeMap<u64, HashMap<String, Group::Struct>>>,

	/// SCM resources organized by provider handle and group ID.
	pub SourceControlManagementResources:
		Arc<BBTreeMap<u64, HashMap<String, Vec<Resource::Struct>>>>,

	/// Counter for generating unique SCM provider handles.
	pub NextSourceControlManagementProviderHandle:Arc<AtomicU32>,

	/// Handle of the currently active SCM provider (0 = none selected).
	pub ActiveSourceControlManagementProvider:Arc<AtomicU32>,
}

impl Default for MarkerState {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[MarkerState] Initializing default marker state..."
		);

		Self {
			ActiveCustomDocuments:Arc::new(BBTreeMap::new()),

			ActiveStatusBarItems:Arc::new(BBTreeMap::new()),

			SourceControlManagementProviders:Arc::new(BBTreeMap::new()),

			SourceControlManagementGroups:Arc::new(BBTreeMap::new()),

			SourceControlManagementResources:Arc::new(BBTreeMap::new()),

			NextSourceControlManagementProviderHandle:Arc::new(AtomicU32::new(
				1,
			)),

			ActiveSourceControlManagementProvider:Arc::new(AtomicU32::new(0)),
		}
	}
}

impl MarkerState {
	/// Gets the next available unique identifier for an SCM provider.
	pub fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.NextSourceControlManagementProviderHandle
			.fetch_add(1, AtomicOrdering::Relaxed)
	}

	/// Gets all active custom documents.
	pub fn GetCustomDocuments(
		&self,
	) -> HashMap<String, CustomDocumentStateDTO> {
		self.ActiveCustomDocuments.range_cloned::<String, _>(..).collect()
	}

	/// Adds or updates a custom document.
	pub fn AddOrUpdateCustomDocument(
		&self,

		id:String,

		document:CustomDocumentStateDTO,
	) {
		let _ = self.ActiveCustomDocuments.insert(id, document);

		dev_log!("extensions", "[MarkerState] Custom document added/updated");
	}

	/// Removes a custom document by its ID.
	pub fn RemoveCustomDocument(&self, id:&str) {
		self.ActiveCustomDocuments.remove(id);

		dev_log!("extensions", "[MarkerState] Custom document removed: {}", id);
	}

	/// Gets all active status bar items.
	pub fn GetStatusBarItems(&self) -> HashMap<String, Struct> {
		self.ActiveStatusBarItems.range_cloned::<String, _>(..).collect()
	}

	/// Adds or updates a status bar item.
	pub fn AddOrUpdateStatusBarItem(&self, id:String, item:Struct) {
		let _ = self.ActiveStatusBarItems.insert(id, item);

		dev_log!("extensions", "[MarkerState] Status bar item added/updated");
	}

	/// Removes a status bar item by its ID.
	pub fn RemoveStatusBarItem(&self, id:&str) {
		self.ActiveStatusBarItems.remove(id);

		dev_log!("extensions", "[MarkerState] Status bar item removed: {}", id);
	}
}
