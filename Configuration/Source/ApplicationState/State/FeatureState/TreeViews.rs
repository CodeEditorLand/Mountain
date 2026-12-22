//! # LibraryMountain::ApplicationState::State::FeatureState::TreeViews: tree view table
//!
//! ## Contract
//!
//! - `TreeViewState`: holds `ActiveTreeViews`, a `BBTreeMap<String,
//!   TreeViewStateDTO>` keyed by view id behind `Arc`.
//! - `GetAll() -> HashMap<String, TreeViewStateDTO>` and `Get(<ID>) ->
//!   Option<TreeViewStateDTO>`: clones of the stored views.
//! - `AddOrUpdate(<ID>, <TreeView>) -> ()`, `Remove(<ID>) -> ()`, `Clear() ->
//!   ()`, `Count() -> usize` and `Contains(<ID>) -> bool`: mutate and report
//!   the table.
//! - `SetVisible(<ID>, <Visible>) -> ()`: flips `IsVisible` on the entry under
//!   `<ID>`; a no-op when the view is not registered.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored view.
//! - Refuses an unknown `<ID>`: `Get` returns `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `SetVisible` does not create a missing entry; `BBTreeMap::update` yields
//!   no entry and the call ends silently.
//! - `AddOrUpdate` ignores the `Result` from `BBTreeMap::insert`; `Remove` and
//!   `Clear` ignore the removed value.
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.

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
	///
	/// Does nothing when `<id>` is not registered: `BBTreeMap::update` runs the
	/// closure only on an existing entry.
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
