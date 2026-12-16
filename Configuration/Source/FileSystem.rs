//! Native file explorer surface for the workspace sidebar. Mountain owns the
//! tree view provider; URIs flow through `CommonLibrary::FileSystem` traits.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// File explorer TreeView provider for the workspace sidebar.
pub mod FileExplorerViewProvider;
