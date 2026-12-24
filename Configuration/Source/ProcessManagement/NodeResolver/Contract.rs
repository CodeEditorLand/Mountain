//! # LibraryMountain::ProcessManagement::NodeResolver::Contract: Node result types
//!
//! ## Contract
//!
//! - Declares the Node result vocabulary: `NodeExecutableName`, `NodeSource`
//!   and `ResolvedNode`.
//! - `MUST` keep each type at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one type.

/// Platform-specific Node executable filename.
pub mod NodeExecutableName;

/// Probe that produced a resolved Node binary.
pub mod NodeSource;

/// Resolved Node binary and the probe that produced it.
pub mod ResolvedNode;
