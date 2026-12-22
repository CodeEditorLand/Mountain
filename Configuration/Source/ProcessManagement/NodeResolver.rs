//! # LibraryMountain::ProcessManagement::NodeResolver: Node binary resolution
//!
//! ## Contract
//!
//! - Declares the Node binary resolution children: `CheckMinMajor`,
//!   `ExpandHome`, `NodeExecutableName`, `NodeSource`, `QueryNodeVersion`,
//!   `ResolveNodeBinary`, `ResolveUncached`, `ResolvedNode`, `TryAsdf`,
//!   `TryFnm`, `TryHomebrew`, `TryNvm`, `TryOverride`, `TryShipped` and
//!   `TryVolta`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own probe or
//!   type.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Warn when the resolved Node major version is below `Require`.
pub mod CheckMinMajor;

/// Expand a leading `~/` against `$HOME`.
pub mod ExpandHome;

/// Return the platform-specific Node executable filename.
pub mod NodeExecutableName;

/// Name the probe that produced a resolved Node binary.
pub mod NodeSource;

/// Query a Node binary's reported version.
pub mod QueryNodeVersion;

/// Resolve and cache the Node binary for the process lifetime.
pub mod ResolveNodeBinary;

/// Run the first-hit-wins Node probe ladder.
pub mod ResolveUncached;

/// Pair a resolved Node path with its source.
pub mod ResolvedNode;

/// Probe asdf's shim for Node.
pub mod TryAsdf;

/// Probe fnm's multishell and current directories for Node.
pub mod TryFnm;

/// Probe Homebrew prefixes for Node.
pub mod TryHomebrew;

/// Probe nvm's active bin and installed versions for Node.
pub mod TryNvm;

/// Resolve the `Pick` override path for Node.
pub mod TryOverride;

/// Probe the bundled/sidecar Node layouts.
pub mod TryShipped;

/// Probe Volta's shim for Node.
pub mod TryVolta;
