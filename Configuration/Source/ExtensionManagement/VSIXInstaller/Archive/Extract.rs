//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract: VSIX payload extraction
//!
//! ## Contract
//!
//! - `ExtractPayload::Fn`: extracts the `extension/` subtree, rejecting
//!   zip-slip entries and promoting executable bits on Unix.
//! - `Validate_Field::Fn`: rejects unsafe manifest field values.
//! - `Normalise_Platform::Fn`: normalises a target platform.
//! - `Platform_From_VSIX_Name::Fn`: platform encoded in a VSIX file name.
//! - `Sibling_Name::Fn`: unique hidden sibling name for staging/backup.
//! - `Staging_Counter::Const`: monotonic staging/backup counter.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each item.

/// Extracts the `extension/` subtree of a VSIX archive.
pub mod ExtractPayload;

/// Rejects unsafe manifest field values.
pub mod Validate_Field;

/// Normalises a requested target platform.
pub mod Normalise_Platform;

/// Platform encoded in a VSIX file name.
pub mod Platform_From_VSIX_Name;

/// Unique hidden sibling name for staging or backup.
pub mod Sibling_Name;

/// Monotonic staging/backup directory counter.
pub mod Staging_Counter;
