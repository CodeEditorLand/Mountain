//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Read: VSIX manifest reading
//!
//! ## Contract
//!
//! - `ReadFullManifest::Fn`: reads and parses `extension/package.json`.
//! - `ReadManifestFacts::Fn`: reads publisher, name and version facts.
//! - `ReadStringField::Fn`: non-empty string field from a manifest value.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Reads and parses `extension/package.json`.
pub mod ReadFullManifest;

/// Reads publisher, name and version facts.
pub mod ReadManifestFacts;

/// Returns a non-empty string field from a manifest value.
pub mod ReadStringField;
