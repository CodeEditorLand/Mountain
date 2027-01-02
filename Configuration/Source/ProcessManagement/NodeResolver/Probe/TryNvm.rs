//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm: nvm Node probe
//!
//! ## Contract
//!
//! - `Fn::Fn() -> Option<ResolvedNode::ContractResolvedNode>`: tries the `Nvm`
//!   row of `Common::Probe::ToolInstall` (`NVM_BIN/<node>`), then walks the
//!   `NvmVersions` row (`$NVM_DIR` or `$HOME/.nvm`, then `versions/node`) and
//!   resolves nvm's `alias/default` chain (`default` -> another alias such as
//!   `lts-iron` -> a version or version prefix) against the installed
//!   `<version>` directories. When the alias is missing or unresolvable it
//!   picks the highest installed version by numeric `major.minor.patch`
//!   ordering (lexicographic tie-break), returning `NodeSource::Nvm`.
//! - `MUST` read its install roots from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism: `ToolInstall::Query::FirstDir::Fn` on
//!   `ToolInstall::Environment::Nvm::Const` and
//!   `ToolInstall::Environment::NvmVersions::Const`).
//! - Refuses missing `NVM_BIN`/`NVM_DIR`/`HOME` or no installed version by
//!   returning `None` (mechanism: `Option`/`?` and `read_dir`).
//! - Declares the nvm probe children: `Fn` (the probe entry point),
//!   `ReadAlias`, `DefaultAlias` and `MatchInstalled` (alias resolution), and
//!   `VersionParts` and `CompareVersions` (numeric version ordering).
//! - `MUST` keep each child at its declared module path.
//!
//! ## Limits
//!
//! - Reads alias files only from `<NVM_DIR>/alias/`; nvm-windows'
//!   `settings.txt` `path` override is not consulted.
//! - An alias chain longer than eight hops is treated as unresolvable and falls
//!   back to the highest installed version.
//! - Prerelease or non-numeric version directory names rank below numeric parts
//!   and are ordered lexicographically.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// nvm Node probe entry point.
pub mod Fn;

/// Reads one nvm alias file and returns its trimmed target.
mod ReadAlias;

/// Follows nvm's `alias/default` chain to an installed version directory.
mod DefaultAlias;

/// Resolves an alias value to an installed version directory name.
mod MatchInstalled;

/// Numeric `major.minor.patch` components of a version directory name.
mod VersionParts;

/// Compares two version directory names numerically, then lexicographically.
mod CompareVersions;
