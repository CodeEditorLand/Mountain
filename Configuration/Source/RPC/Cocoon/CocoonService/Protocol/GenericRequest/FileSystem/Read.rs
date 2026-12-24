//! # GenericRequest::FileSystem::Read: read and stat handlers
//!
//! ## Contract
//!
//! - Declares the six read-side file-system handler modules: `ReadFile`,
//!   `ReadFileURI`, `Readdir`, `ReaddirURI`, `Stat` and `StatURI`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// Reads a file by path.
pub mod ReadFile;

/// Reads a file by URI.
pub mod ReadFileURI;

/// Lists a directory by path.
pub mod Readdir;

/// Lists a directory by URI.
pub mod ReaddirURI;

/// Stats a path.
pub mod Stat;

/// Stats a path by URI.
pub mod StatURI;
