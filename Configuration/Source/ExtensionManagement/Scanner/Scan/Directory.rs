//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Directory: scan entry and root classification
//!
//! ## Contract
//!
//! - `ScanDirectoryForExtensions::Fn`: scans one directory for extension
//!   manifests and returns the accepted descriptions.
//! - `IsUserExtensionScanPath::Fn`: true only for a user-writable extension
//!   root.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Scans a single directory for valid extensions.
pub mod ScanDirectoryForExtensions;

/// Classifies a scan path as user-writable or built-in.
pub mod IsUserExtensionScanPath;
