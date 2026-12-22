//! # LibraryMountain::Command::TreeView: Tauri tree-view commands
//!
//! ## Contract
//!
//! - Declares the eight wire-bound tree-view commands (`GetTreeViewChildren`,
//!   `GetTreeViewItem`, `OnTreeViewExpansionChanged`,
//!   `OnTreeViewSelectionChanged`, `PersistTreeView`, `RefreshTreeView`,
//!   `RestoreTreeView`, `RevealTreeViewItem`).
//! - `MUST NOT` hold a definition of its own; each child owns its command.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `<Child>` owns each command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Fetches the children of a tree node through the `TreeView::Provider::Trait`
/// registry.
pub mod GetTreeViewChildren;

/// Fetches one tree item's metadata through the
/// `TreeView::Provider::Trait` registry.
pub mod GetTreeViewItem;

/// Reports a tree node expansion or collapse to the
/// `TreeView::Provider::Trait` registry.
pub mod OnTreeViewExpansionChanged;

/// Reports a tree selection change to the `TreeView::Provider::Trait`
/// registry.
pub mod OnTreeViewSelectionChanged;

/// Persists tree-view state through the `TreeView::Provider::Trait` registry.
pub mod PersistTreeView;

/// Requests a tree-view refresh through the `TreeView::Provider::Trait`
/// registry.
pub mod RefreshTreeView;

/// Restores tree-view state through the `TreeView::Provider::Trait` registry.
pub mod RestoreTreeView;

/// Reveals a tree item through the `TreeView::Provider::Trait` registry.
pub mod RevealTreeViewItem;
