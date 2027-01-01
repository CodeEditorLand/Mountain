//! # LibraryMountain::ExtensionManagement::Gallery::API::Download: VSIX download
//!
//! ## Contract
//!
//! - `Download::Fn`: downloads the VSIX for an identifier/version.
//! - `Download_With::Fn`: platform-aware download.
//! - `Download_With_Options::Fn`: download with pre-release/engine filters.
//! - `Is_SHA256_Hex::Fn`: whether text is a 64-char hex digest.
//! - `Expected_SHA256::Fn`: published SHA-256 digest from metadata.
//! - `SHA256_Hex::Fn`: lowercase hex SHA-256 of bytes.
//! - `Published_SHA256::Fn`: published digest inline or from `files.sha256`.
//! - `Verify_Signature::Fn`: fetches and verifies a registry-published
//!   signature archive against the staged VSIX.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Downloads the VSIX for an identifier and version.
pub mod Download;

/// Platform-aware download.
pub mod Download_With;

/// Download with pre-release and engine filters.
pub mod Download_With_Options;

/// Whether text is a 64-character hex SHA-256 digest.
pub mod Is_SHA256_Hex;

/// Published SHA-256 digest from metadata.
pub mod Expected_SHA256;

/// Lowercase hex SHA-256 of bytes.
pub mod SHA256_Hex;

/// Published digest inline or fetched from the registry's digest URL.
pub mod Published_SHA256;

/// Fetches and verifies a registry-published signature archive.
pub mod Verify_Signature;
