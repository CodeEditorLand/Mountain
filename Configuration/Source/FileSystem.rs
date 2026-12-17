//! # Mountain::FileSystem: workspace file explorer
//!
//! ## What this is
//!
//! Native file explorer surface for the workspace sidebar: Mountain owns the
//! tree view provider (`FileExplorerViewProvider`), with URIs flowing through
//! `CommonLibrary::FileSystem` traits.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the provider owns
//!   listing.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// File explorer TreeView provider for the workspace sidebar.
pub mod FileExplorerViewProvider;
