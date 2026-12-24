//! # LibraryMountain::ProcessManagement::NodeResolver: Node binary resolution
//!
//! ## Contract
//!
//! - Declares the Node binary resolution categories: `Contract`
//!   (`NodeExecutableName`, `NodeSource`, `ResolvedNode`), `Probe` (`TryAsdf`,
//!   `TryFnm`, `TryHomebrew`, `TryNvm`, `TryOverride`, `TryShipped`,
//!   `TryVolta`), `Resolve` (`ResolveNodeBinary`, `ResolveUncached`) and
//!   `Support` (`CheckMinMajor`, `ExpandHome`, `QueryNodeVersion`).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own probe or
//!   type.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Node result types and probe identity.
pub mod Contract;

/// First-hit-wins Node probe implementations.
pub mod Probe;

/// Cached and uncached Node resolution.
pub mod Resolve;

/// Probe support helpers: home expansion, version query and minimum-major
/// warning.
pub mod Support;
