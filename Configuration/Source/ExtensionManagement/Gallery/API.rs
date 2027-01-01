//! # LibraryMountain::ExtensionManagement::Gallery::API: gallery API entry points
//!
//! ## Contract
//!
//! - Declares `Search` (search endpoints), `Query` (identifier queries),
//!   `Download` (VSIX download, checksum and signature verification),
//!   `Manifest` (control manifest and clock) and `Translation`
//!   (core-translation asset lookup).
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

/// Core-translation asset lookup.
pub mod Translation;
