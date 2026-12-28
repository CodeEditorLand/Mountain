//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version: semver ordering
//!
//! ## Contract
//!
//! - `Compare_Version::Fn`: compares two registry version strings in semver
//!   order (delegates to `Hosted::ExtensionCompatibility`).
//! - `Is_PreRelease::Fn`: whether a version carries a semver pre-release
//!   suffix.
//! - `Parse_Version_Core::Fn`: numeric `major.minor.patch` core.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Compares two registry version strings.
pub mod Compare_Version;

/// Whether a version string carries a pre-release suffix.
pub mod Is_PreRelease;

/// Parses the numeric core of one version string.
pub mod Parse_Version_Core;
