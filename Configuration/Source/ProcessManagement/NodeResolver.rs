//! # Mountain::ProcessManagement::NodeResolver: Node binary resolution
//!
//! ## What this is
//!
//! Resolves the Node.js binary used to spawn Cocoon; first hit wins and is
//! cached in `OnceLock`: `Pick` override → shipped (`Resources/Node/bin/node`)
//! → fnm → volta → asdf → nvm → homebrew → PATH `node`. It declares
//! `CheckMinMajor`, `ExpandHome`, `NodeExecutableName`, `NodeSource`,
//! `QueryNodeVersion`, `ResolveNodeBinary`, `ResolveUncached`, `ResolvedNode`,
//! `TryAsdf`, `TryFnm`, `TryHomebrew`, `TryNvm`, `TryOverride`, `TryShipped`
//! and `TryVolta`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   probe.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Checkminmajor module.
pub mod CheckMinMajor;

/// Expandhome module.
pub mod ExpandHome;

/// Nodeexecutablename module.
pub mod NodeExecutableName;

/// Nodesource module.
pub mod NodeSource;

/// Querynodeversion module.
pub mod QueryNodeVersion;

/// Resolvenodebinary module.
pub mod ResolveNodeBinary;

/// Resolveuncached module.
pub mod ResolveUncached;

/// Resolvednode module.
pub mod ResolvedNode;

/// Tryasdf module.
pub mod TryAsdf;

/// Tryfnm module.
pub mod TryFnm;

/// Tryhomebrew module.
pub mod TryHomebrew;

/// Trynvm module.
pub mod TryNvm;

/// Tryoverride module.
pub mod TryOverride;

/// Tryshipped module.
pub mod TryShipped;

/// Tryvolta module.
pub mod TryVolta;
