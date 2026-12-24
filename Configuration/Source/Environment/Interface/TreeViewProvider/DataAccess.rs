//! # LibraryMountain::Environment::Interface::TreeViewProvider::DataAccess: tree-view data fetchers
//!
//! ## Contract
//!
//! - `GetChildren::Fn(<Env>, <ViewID>, <ElementHandle>) -> Result<Vec<Value>,
//!   Error_Common::Enum>`: uses the view's native `Provider` when present;
//!   otherwise reverse-calls the sidecar `$getChildren` with a 10 s timeout and
//!   parses `Vec<Value>`.
//! - `GetTreeItem::Fn(<Env>, <ViewID>, <ElementHandle>) -> Result<Value,
//!   Error_Common::Enum>`: uses the native provider when present; otherwise
//!   reverse-calls the sidecar `$getTreeItem` with a 5 s timeout and returns
//!   the raw reply.
//! - Refuses an unknown view, or a view with neither native provider nor
//!   sidecar, with `TreeViewProviderNotFound`; RPC and native errors propagate
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The native provider's return value is passed through without parsing.
//! - `GetTreeItem` does not parse the proxied reply; `GetChildren` parses the
//!   proxied reply as `Vec<Value>` and returns a serde error otherwise.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Fetches the children of a tree element.
pub mod GetChildren;

/// Fetches the tree item for a tree element.
pub mod GetTreeItem;
