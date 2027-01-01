//! # LibraryMountain::Environment::Interface::TreeViewProvider: `TreeView::Provider::Trait` facade
//!
//! ## Contract
//!
//! - Implements `TreeView::Provider::Trait` for `MountainEnvironment`:
//!   `RegisterTreeDataProvider` / `UnregisterTreeDataProvider` delegate to
//!   `Registration`; `GetChildren` / `GetTreeItem` to `DataAccess`;
//!   `SetTreeViewMessage` / `SetTreeViewTitle` / `SetTreeViewBadge` to
//!   `UIState`; `OnTreeNodeExpanded` / `OnTreeSelectionChanged` to `Events`;
//!   `PersistTreeViewState` / `RestoreTreeViewState` to `StatePersistence`;
//!   `RevealTreeItem` / `RefreshTreeView` to `Visibility`.
//! - Errors from the helpers propagate as `Common::ErrorCommon` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Holds no behaviour of its own; the per-operation invariants live in the
//!   six private child modules.

// Private helper modules (not re-exported)
mod Registration;

mod DataAccess;

mod UIState;

mod Events;

mod StatePersistence;

mod Visibility;

#[async_trait]
impl TreeView::Provider::TreeViewProviderTrait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	/// Registers a tree data provider for a view.
	async fn RegisterTreeDataProvider(
		&self,

		view_identifier: String,

		options: serde_json::Value,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		Registration::RegisterTreeDataProvider::Fn(
			self,
			view_identifier,
			options,
		)
		.await
	}

	/// Removes the tree data provider for a view.
	async fn UnregisterTreeDataProvider(
		&self,

		view_identifier: String,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		Registration::UnregisterTreeDataProvider::Fn(self, view_identifier)
			.await
	}

	/// Returns the child items for a view element.
	async fn GetChildren(
		&self,

		view_identifier: String,

		element_handle: Option<String>,
	) -> Result<Vec<serde_json::Value>, Common::Error::Common::ErrorCommon>
	{
		DataAccess::GetChildren::Fn(self, view_identifier, element_handle).await
	}

	/// Returns the tree item for a view element.
	async fn GetTreeItem(
		&self,

		view_identifier: String,

		element_handle: String,
	) -> Result<serde_json::Value, Common::Error::Common::ErrorCommon> {
		DataAccess::GetTreeItem::Fn(self, view_identifier, element_handle).await
	}

	/// Sets or clears the message shown for a view.
	async fn SetTreeViewMessage(
		&self,

		view_identifier: String,

		message: Option<String>,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		UIState::SetTreeViewMessage::Fn(self, view_identifier, message).await
	}

	/// Sets a view's title and description.
	async fn SetTreeViewTitle(
		&self,

		view_identifier: String,

		title: Option<String>,

		description: Option<String>,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		UIState::SetTreeViewTitle::Fn(self, view_identifier, title, description)
			.await
	}

	/// Sets or clears a view's badge.
	async fn SetTreeViewBadge(
		&self,

		view_identifier: String,

		badge: Option<serde_json::Value>,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		UIState::SetTreeViewBadge::Fn(self, view_identifier, badge).await
	}

	/// Records that a tree node was expanded or collapsed.
	async fn OnTreeNodeExpanded(
		&self,

		view_identifier: String,

		element_handle: String,

		is_expanded: bool,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		Events::OnTreeNodeExpanded::Fn(
			self,
			view_identifier,
			element_handle,
			is_expanded,
		)
		.await
	}

	/// Records a change of selected tree nodes.
	async fn OnTreeSelectionChanged(
		&self,

		view_identifier: String,

		selected_handles: Vec<String>,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		Events::OnTreeSelectionChanged::Fn(
			self,
			view_identifier,
			selected_handles,
		)
		.await
	}

	/// Persists and returns the view's current state.
	async fn PersistTreeViewState(
		&self,

		view_identifier: String,
	) -> Result<serde_json::Value, Common::Error::Common::ErrorCommon> {
		StatePersistence::PersistTreeViewState::Fn(self, view_identifier).await
	}

	/// Restores a view's state from `state_value`.
	async fn RestoreTreeViewState(
		&self,

		view_identifier: String,

		state_value: serde_json::Value,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		StatePersistence::RestoreTreeViewState::Fn(
			self,
			view_identifier,
			state_value,
		)
		.await
	}

	/// Reveals a tree item in the UI.
	async fn RevealTreeItem(
		&self,

		view_identifier: String,

		item_handle: String,

		options: serde_json::Value,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		Visibility::RevealTreeItem::Fn(
			self,
			view_identifier,
			item_handle,
			options,
		)
		.await
	}

	/// Refreshes a view, optionally for specific items.
	async fn RefreshTreeView(
		&self,

		view_identifier: String,

		items_to_refresh: Option<serde_json::Value>,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		Visibility::RefreshTreeView::Fn(self, view_identifier, items_to_refresh)
			.await
	}
}

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};
use async_trait::async_trait;
