//! # GenericRequest::FileSystem::Write: write and mutate handlers
//!
//! ## Contract
//!
//! - Declares the six write-side file-system handler modules: `Copy`,
//!   `CreateDir`, `Delete`, `Rename`, `WriteFile` and `WriteFileURI`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// Copies a file or directory.
pub mod Copy;

/// Creates a directory tree.
pub mod CreateDir;

/// Deletes a file or directory tree.
pub mod Delete;

/// Renames or moves a path.
pub mod Rename;

/// Writes a file by path.
pub mod WriteFile;

/// Writes a file by URI.
pub mod WriteFileURI;
