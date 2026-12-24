//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive: VSIX archive
//!
//! ## Contract
//!
//! - Declares `Read` (manifest reading) and `Extract` (payload extraction and
//!   manifest-field guards).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.

/// Manifest reading from a VSIX archive.
pub mod Read;

/// Payload extraction and manifest-field guards.
pub mod Extract;
