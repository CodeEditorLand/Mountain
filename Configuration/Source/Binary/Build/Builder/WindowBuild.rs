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

/// Checks whether a configured Tauri dev URL is actually accepting connections.
pub mod Dev_URL_Reachable;

/// Resolves the WebView2 CDP port for the main window.
pub mod CdpPort;

/// Whether the main window trusts every WebView2 permission request.
pub mod Trust_All_Permissions;
