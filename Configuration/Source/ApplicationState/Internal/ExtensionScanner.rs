//! Scans registered extension directories and populates the extension
//! registry state. Handles partial failures gracefully.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension cache loading from disk.
pub mod LoadFromCache;

/// Extension directory scanning and registry population.
pub mod ScanAndPopulateExtensions;
