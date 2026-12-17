//! # Mountain::ApplicationState::Internal::ExtensionScanner
//!
//! ## What this is
//!
//! Scans registered extension directories and populates the extension registry
//! state, handling partial failures gracefully; it declares `LoadFromCache`
//! and `ScanAndPopulateExtensions` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Partial failures: per-extension failures are tolerated rather than
//!   aborting the scan.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension cache loading from disk.
pub mod LoadFromCache;

/// Extension directory scanning and registry population.
pub mod ScanAndPopulateExtensions;
