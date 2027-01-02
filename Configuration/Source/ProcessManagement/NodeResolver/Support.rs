//! # LibraryMountain::ProcessManagement::NodeResolver::Support: probe support helpers
//!
//! ## Contract
//!
//! - Declares the probe helpers: `CheckMinMajor`, `ExpandHome` and
//!   `QueryNodeVersion`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Warns when the resolved Node major version is below the shared runtime Node
/// minimum (`Hosted::Environment::Toolchain::Requirement::Node_Minimum`).
pub mod CheckMinMajor;

/// Expands a leading `~/` against `$HOME`.
pub mod ExpandHome;

/// Queries a Node binary's reported version.
pub mod QueryNodeVersion;
