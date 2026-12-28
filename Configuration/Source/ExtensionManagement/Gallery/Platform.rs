//! # LibraryMountain::ExtensionManagement::Gallery::Platform: platform and version policy
//!
//! ## Contract
//!
//! - Declares `Target` (platform spelling, ranking and safe segments),
//!   `Version` (semver ordering and pre-release checks) and `Engine`
//!   (`engines.vscode` range evaluation). Each leaf is the Mountain facade over
//!   the one `Hosted::ExtensionCompatibility` owner.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each policy.

/// Target-platform spelling, ranking and safe segments.
pub mod Target;

/// Semver ordering and pre-release checks.
pub mod Version;

/// `engines.vscode` range evaluation.
pub mod Engine;
