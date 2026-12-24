//! # LibraryMountain::Command::Bootstrap::Test: bootstrap unit tests
//!
//! ## Contract
//!
//! - Declares the bootstrap test leaves: `ValidateCommandParameters`,
//!   `PickWorkspaceFolderOptions` and `WorkspaceFolderParent`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each test.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[cfg(test)]
mod ValidateCommandParameters;

#[cfg(test)]
mod PickWorkspaceFolderOptions;

#[cfg(test)]
mod WorkspaceFolderParent;
