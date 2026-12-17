//! # Mountain::Environment::TreeViewProvider
//!
//! ## What this is
//!
//! `TreeView::Provider::Trait` for `MountainEnvironment`: the single impl block
//! delegates `RegisterTreeDataProvider`, `UnregisterTreeDataProvider`,
//! `GetChildren`, `GetTreeItem`, `SetTreeViewMessage`, `SetTreeViewTitle`,
//! `SetTreeViewBadge`, `OnTreeNodeExpanded`, `OnTreeSelectionChanged`,
//! `PersistTreeViewState`, `RestoreTreeViewState`, `RevealTreeItem` and
//! `RefreshTreeView` to private modules `Registration`, `DataAccess`,
//! `UIState`, `Events`, `StatePersistence` and `Visibility`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: child errors propagate as `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use CommonLibrary::{TreeView, TreeView::Provider::Trait as _};
use async_trait::async_trait;

// Private helper modules (not re-exported)
mod Registration;

mod DataAccess;

mod UIState;

mod Events;

mod StatePersistence;

mod Visibility;

#[async_trait]
impl TreeView::Provider::Trait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	async fn RegisterTreeDataProvider(
		&self,

		view_identifier:String,

		options:serde_json::Value,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		Registration::register_tree_data_provider(
			self,
			view_identifier,
			options,
		)
		.await
	}

	async fn UnregisterTreeDataProvider(
		&self,

		view_identifier:String,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		Registration::unregister_tree_data_provider(self, view_identifier).await
	}

	async fn GetChildren(
		&self,

		view_identifier:String,

		element_handle:Option<String>,
	) -> Result<Vec<serde_json::Value>, CommonLibrary::Error::Common::Enum>
	{
		DataAccess::get_children(self, view_identifier, element_handle).await
	}

	async fn GetTreeItem(
		&self,

		view_identifier:String,

		element_handle:String,
	) -> Result<serde_json::Value, CommonLibrary::Error::Common::Enum> {
		DataAccess::get_tree_item(self, view_identifier, element_handle).await
	}

	async fn SetTreeViewMessage(
		&self,

		view_identifier:String,

		message:Option<String>,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		UIState::set_tree_view_message(self, view_identifier, message).await
	}

	async fn SetTreeViewTitle(
		&self,

		view_identifier:String,

		title:Option<String>,

		description:Option<String>,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		UIState::set_tree_view_title(self, view_identifier, title, description)
			.await
	}

	async fn SetTreeViewBadge(
		&self,

		view_identifier:String,

		badge:Option<serde_json::Value>,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		UIState::set_tree_view_badge(self, view_identifier, badge).await
	}

	async fn OnTreeNodeExpanded(
		&self,

		view_identifier:String,

		element_handle:String,

		is_expanded:bool,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		Events::on_tree_node_expanded(
			self,
			view_identifier,
			element_handle,
			is_expanded,
		)
		.await
	}

	async fn OnTreeSelectionChanged(
		&self,

		view_identifier:String,

		selected_handles:Vec<String>,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		Events::on_tree_selection_changed(
			self,
			view_identifier,
			selected_handles,
		)
		.await
	}

	async fn PersistTreeViewState(
		&self,

		view_identifier:String,
	) -> Result<serde_json::Value, CommonLibrary::Error::Common::Enum> {
		StatePersistence::persist_tree_view_state(self, view_identifier).await
	}

	async fn RestoreTreeViewState(
		&self,

		view_identifier:String,

		state_value:serde_json::Value,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		StatePersistence::restore_tree_view_state(
			self,
			view_identifier,
			state_value,
		)
		.await
	}

	async fn RevealTreeItem(
		&self,

		view_identifier:String,

		item_handle:String,

		options:serde_json::Value,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		Visibility::reveal_tree_item(
			self,
			view_identifier,
			item_handle,
			options,
		)
		.await
	}

	async fn RefreshTreeView(
		&self,

		view_identifier:String,

		items_to_refresh:Option<serde_json::Value>,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		Visibility::refresh_tree_view(self, view_identifier, items_to_refresh)
			.await
	}
}
