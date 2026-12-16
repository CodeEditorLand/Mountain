//! # TreeViewState Module (ApplicationState)
//!
//! ## RESPONSIBILITIES
//! Manages tree view providers state including tree view metadata, data,
//! and presentation state.
//!
//! ## ARCHITECTURAL ROLE
//! TreeViewState is part of the **FeatureState** module, representing
//! tree view providers state organized by tree view ID.
//!
//! ## KEY COMPONENTS
//! - TreeViewState: Main struct containing active tree views map
//! - Default: Initialization implementation
//! - Helper methods: Tree view manipulation utilities
//!
//! ## ERROR HANDLING
//! - Thread-safe access via `Arc<Mutex<...>>`
//!
//! ## LOGGING
//! State changes are logged at appropriate levels (debug, info, warn, error).
//!
//! ## PERFORMANCE CONSIDERATIONS
//! - Lock mutexes briefly and release immediately
//! - Avoid nested locks to prevent deadlocks
//! - Use Arc for shared ownership across threads
//!
//! ## TODO
//! - [ ] Add tree view validation invariants
//! - [ ] Implement tree view lifecycle events
//! - [ ] Add tree view metrics collection

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO,
	dev_log,
};

/// Active tree views state containing tree views by ID.
#[derive(Clone)]
pub struct TreeViewState {
	/// Active tree views organized by ID.
	pub ActiveTreeViews:Arc<BBTreeMap<String, TreeViewStateDTO>>,
}

impl Default for TreeViewState {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[TreeViewState] Initializing default tree view state..."
		);

		Self { ActiveTreeViews:Arc::new(BBTreeMap::new()) }
	}
}

impl TreeViewState {
	/// Gets all active tree views.
	pub fn GetAll(&self) -> HashMap<String, TreeViewStateDTO> {
		self.ActiveTreeViews.range_cloned::<String, _>(..).collect()
	}

	/// Gets a tree view by its ID.
	pub fn Get(&self, id:&str) -> Option<TreeViewStateDTO> {
		self.ActiveTreeViews.read(id, |_, View| View.clone())
	}

	/// Adds or updates a tree view.
	pub fn AddOrUpdate(&self, id:String, tree_view:TreeViewStateDTO) {
		let _ = self.ActiveTreeViews.insert(id, tree_view);

		dev_log!("extensions", "[TreeViewState] Tree view added/updated");
	}

	/// Removes a tree view by its ID.
	pub fn Remove(&self, id:&str) {
		self.ActiveTreeViews.remove(id);

		dev_log!("extensions", "[TreeViewState] Tree view removed: {}", id);
	}

	/// Clears all active tree views.
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let _ = self.ActiveTreeViews.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			self.ActiveTreeViews.remove(&ID);
		}

		dev_log!("extensions", "[TreeViewState] All tree views cleared");
	}

	/// Gets the count of active tree views.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveTreeViews.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Checks if a tree view exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.ActiveTreeViews.contains_key(id)
	}

	/// Updates the visibility state for a tree view by ID.
	/// Creates a minimal entry if the view is not yet registered.
	pub fn SetVisible(&self, id:&str, visible:bool) {
		self.ActiveTreeViews.update(id, |_, entry| {
			entry.IsVisible = visible;
		});

		dev_log!(
			"extensions",
			"[TreeViewState] visibility id={} visible={}",
			id,
			visible
		);
	}
}
