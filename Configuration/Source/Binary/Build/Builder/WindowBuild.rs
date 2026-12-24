//! # LibraryMountain::Binary::Build::Builder::WindowBuild: main window construction
//!
//! ## Contract
//!
//! - Declares `WindowBuild` (window construction) and `FolderQuery` (recent
//!   folder query).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.

/// Creates and configures the hidden main application window.
pub mod WindowBuild;

/// Builds the recent-folder query for the initial URL.
pub mod FolderQuery;
