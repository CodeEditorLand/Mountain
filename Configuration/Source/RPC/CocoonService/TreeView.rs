//! Tree-view-domain handlers for `CocoonService`.
//! `GetTreeChildren::Fn`, `RegisterTreeViewProvider::Fn`, plus private
//! helpers `EnqueueTreeViewEmit` (16 ms emit batcher) and `ViewIDHandle`
//! (viewID → registration u32).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetTreeChildren handler: retrieves child items for a tree view node.
pub mod GetTreeChildren;

/// RegisterTreeViewProvider handler: registers a tree view data provider.
pub mod RegisterTreeViewProvider;

pub(crate) mod EnqueueTreeViewEmit;

pub(crate) mod ViewIDHandle;
