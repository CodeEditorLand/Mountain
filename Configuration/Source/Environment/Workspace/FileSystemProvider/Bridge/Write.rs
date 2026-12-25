//! # Write: write leaves
//!
//! ## Contract
//!
//! - Declares the `Write` leaves: `WriteFile`, `CreateDirectory`, `Delete`,
//!   `Rename`, `Copy`, `WriteTimeoutMilliseconds`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// WriteFile.
pub mod WriteFile;

/// CreateDirectory.
pub mod CreateDirectory;

/// Delete.
pub mod Delete;

/// Rename.
pub mod Rename;

/// Copy.
pub mod Copy;

/// WriteTimeoutMilliseconds.
pub mod WriteTimeoutMilliseconds;
