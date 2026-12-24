//! # LibraryMountain::Command::SourceControlManagement::Support: shared SCM helpers
//!
//! ## Contract
//!
//! - Declares `RepositoryCwd` (subprocess working-directory resolution) and
//!   `Porcelain` (git porcelain path parsing).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Git porcelain path parsing helpers.
pub mod Porcelain;

/// Resolves the working directory for SCM git subprocess commands.
pub mod RepositoryCwd;
