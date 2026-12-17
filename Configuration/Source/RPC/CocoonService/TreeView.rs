//! # Mountain::RPC::CocoonService::TreeView: tree-view handlers
//!
//! ## What this is
//!
//! Tree-view-domain handlers for `CocoonService`: `GetTreeChildren::Fn`,
//! `RegisterTreeViewProvider::Fn` plus private helpers `EnqueueTreeViewEmit`
//! (16 ms emit batcher) and `ViewIDHandle` (viewID → registration u32); it
//! declares all four children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own tree
//!   views.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetTreeChildren handler: retrieves child items for a tree view node.
pub mod GetTreeChildren;

/// RegisterTreeViewProvider handler: registers a tree view data provider.
pub mod RegisterTreeViewProvider;

pub(crate) mod EnqueueTreeViewEmit;

pub(crate) mod ViewIDHandle;
