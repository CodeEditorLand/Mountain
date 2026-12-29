//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test: installer tests
//!
//! ## Contract
//!
//! - Declares the installer test leaves.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each test.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[cfg(test)]
mod ValidatesManifestFields;

#[cfg(test)]
mod SignatureVerificationRequiresArchive;

#[cfg(test)]
mod SweepsStaleSiblings;

#[cfg(test)]
mod SignatureManifestRejectsMalformed;

#[cfg(test)]
mod SignaturePackageDetectsTampering;

#[cfg(test)]
mod VerifiesSignedArchiveFixture;

#[cfg(test)]
mod RemovesBackupPaths;

#[cfg(test)]
mod BuildDescriptionProjectsManifest;
