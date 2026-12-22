//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner: extension scanning modules
//!
//! ## Contract
//!
//! - `MUST` declare `LoadFromCache` (manifest cache loading) and
//!   `ScanAndPopulateExtensions` (directory scanning and registry population).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `LoadFromCache` and
//!   `ScanAndPopulateExtensions` own the scan and its partial-failure handling.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension cache loading from disk.
pub mod LoadFromCache;

/// Extension directory scanning and registry population.
pub mod ScanAndPopulateExtensions;
