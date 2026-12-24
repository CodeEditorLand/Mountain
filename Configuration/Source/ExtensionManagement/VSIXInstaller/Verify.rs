//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify: VSIX verification
//!
//! ## Contract
//!
//! - `Verify_SHA256::Fn`: compares a VSIX file's SHA-256 with an expected
//!   digest.
//! - `Verify_Signature::Fn`: explicit unsupported exit for CMS/PKCS#7 signature
//!   verification.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Compares a VSIX file's SHA-256 with an expected digest.
pub mod Verify_SHA256;

/// Explicit unsupported exit for signature verification.
pub mod Verify_Signature;
