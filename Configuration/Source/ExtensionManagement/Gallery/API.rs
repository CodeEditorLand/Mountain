//! # LibraryMountain::ExtensionManagement::Gallery::API: gallery API entry points
//!
//! ## Contract
//!
//! - Declares `Search` (search endpoints), `Query` (identifier queries),
//!   `Download` (VSIX download and checksum) and `Manifest` (control manifest
//!   and clock).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each endpoint.

/// Search endpoints.
pub mod Search;

/// Identifier queries.
pub mod Query;

/// VSIX download and checksum.
pub mod Download;

/// Control manifest and clock.
pub mod Manifest;
