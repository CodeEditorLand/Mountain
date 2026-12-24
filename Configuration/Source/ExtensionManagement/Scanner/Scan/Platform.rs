//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Platform: extension identity and platform
//!
//! ## Contract
//!
//! - `Identifier_Of::Fn`: canonical identifier string for a scanned
//!   description.
//! - `Normalise_Platform::Fn`: normalises one target-platform string to VS
//!   Code's lowercase spelling.
//! - `Platform_From_Manifest::Fn`: platform stamped in a manifest's
//!   `__metadata.targetPlatform`.
//! - `Platform_From_Folder::Fn`: platform encoded in an extension folder name.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Canonical identifier string for a scanned description.
pub mod Identifier_Of;

/// Normalises a target-platform string.
pub mod Normalise_Platform;

/// Platform from a manifest's `__metadata.targetPlatform`.
pub mod Platform_From_Manifest;

/// Platform from an extension folder name.
pub mod Platform_From_Folder;
