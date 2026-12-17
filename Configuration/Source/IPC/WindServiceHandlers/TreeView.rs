//! # Mountain::IPC::WindServiceHandlers::TreeView: tree-view RPC atoms
//!
//! ## What this is
//!
//! Renderer-side tree-view RPC handlers: `GetChildren` maps `tree:getChildren`
//! IPC to `$provideTreeChildren` Cocoon RPC; it declares `GetChildren` and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `GetChildren` owns the
//!   mapping.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod GetChildren;
