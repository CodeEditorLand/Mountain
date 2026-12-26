//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Contract: installer contracts
//!
//! ## Contract
//!
//! - `InstallOutcome::Struct`: everything an IPC handler needs after a
//!   successful install.
//! - `ManifestFacts::Struct`: publisher, name and version facts from a
//!   manifest.
//! - `InstallError::Enum`: distinct install failure shapes.
//! - `SignatureReport::Struct`: evidence from a verified VSIX signature and the
//!   signer's trust state.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each type.

/// Everything an IPC handler needs after a successful install.
pub mod InstallOutcome;

/// Manifest facts needed before writing files.
pub mod ManifestFacts;

/// Distinct install error shapes.
pub mod InstallError;

/// Evidence from a verified VSIX signature and its signer trust state.
pub mod SignatureReport;
