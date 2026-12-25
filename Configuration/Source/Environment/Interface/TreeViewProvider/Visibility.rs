//! # LibraryMountain::Environment::Interface::TreeViewProvider::Visibility: tree-view reveal and refresh
//!
//! ## Contract
//!
//! - `RevealTreeItem::Fn(<Environment>, <ViewIdentifier>, <ItemHandle>,
//!   <Options>) -> Result<(), Error_Common::Enum>`: emits `TreeViewReveal` with
//!   `{itemHandle, options, viewId}`.
//! - `RefreshTreeView::Fn(<Environment>, <ViewIdentifier>, <ItemsToRefresh>) ->
//!   Result<(), Error_Common::Enum>`: emits `TreeViewRefresh` with
//!   `{itemsToRefresh, viewId}`.
//! - Refuses an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not mutate `ActiveTreeViews` or verify that the view exists.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Emits the tree-view refresh event.
pub mod RefreshTreeView;

/// Emits the tree-view reveal event.
pub mod RevealTreeItem;
