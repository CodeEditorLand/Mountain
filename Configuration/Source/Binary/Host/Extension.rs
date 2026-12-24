//! # LibraryMountain::Binary::Host::Extension: extension startup utilities
//!
//! ## Contract
//!
//! - `MUST` declare `ScanPathConfigure` and `ExtensionPopulate` for extension
//!   startup before the workbench finishes loading.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ScanPathConfigure` resolves scan
//!   paths and `ExtensionPopulate` runs the initial scan.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Resolves and records extension scan paths in the application state.
pub mod ScanPathConfigure;

/// Scans configured paths and populates the extension registry.
pub mod ExtensionPopulate;
