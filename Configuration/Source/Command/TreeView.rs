//! # Mountain::Command::TreeView: Tauri tree-view commands
//!
//! ## What this is
//!
//! Bridges tree-view UI requests from Sky (explorer, SCM, debug, extension
//! views) into the `MountainEnvironment::Require<dyn
//! TreeView::Provider::Trait>` registry via eight wire-bound commands:
//! `GetTreeViewChildren`, `GetTreeViewItem`, `OnTreeViewExpansionChanged`,
//! `OnTreeViewSelectionChanged`, `PersistTreeView`, `RefreshTreeView`,
//! `RestoreTreeView` and `RevealTreeViewItem` (event/persist/restore delegate
//! to `TreeView::Provider::Trait`); errors surface as `Result<Value, String>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   command.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Gettreeviewchildren module.
pub mod GetTreeViewChildren;

/// Gettreeviewitem module.
pub mod GetTreeViewItem;

/// Ontreeviewexpansionchanged module.
pub mod OnTreeViewExpansionChanged;

/// Ontreeviewselectionchanged module.
pub mod OnTreeViewSelectionChanged;

/// Persisttreeview module.
pub mod PersistTreeView;

/// Refreshtreeview module.
pub mod RefreshTreeView;

/// Restoretreeview module.
pub mod RestoreTreeView;

/// Revealtreeviewitem module.
pub mod RevealTreeViewItem;
