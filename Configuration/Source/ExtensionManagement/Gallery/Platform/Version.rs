//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version: semver ordering
//!
//! ## Contract
//!
//! - `Compare_Version::Fn`: compares two registry version strings in semver
//!   order.
//! - `Compare_Core::Fn`, `Compare_Pre::Fn`: core and pre-release comparators.
//! - `Is_PreRelease::Fn`: whether a version carries a semver pre-release
//!   suffix.
//! - `Parse_Version_Core::Fn`: numeric `major.minor.patch` core.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Compares two registry version strings.
pub mod Compare_Version;

/// Compares the numeric core of two versions.
pub mod Compare_Core;

/// Compares prerelease suffixes.
pub mod Compare_Pre;

/// Whether a version string carries a pre-release suffix.
pub mod Is_PreRelease;

/// Parses the numeric core of one version string.
pub mod Parse_Version_Core;
