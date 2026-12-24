//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened: recent list
//!
//! ## Contract
//!
//! - `MUST` declare the persistence children `Mutate`, `Path` and `Read`.
//! - `Path` owns the `RecentlyOpened.json` location; `Read` parses it and
//!   `Mutate` rewrites it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own persistence.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Reads, mutates and writes back `RecentlyOpened.json`.
pub mod Mutate;

/// Resolves the `RecentlyOpened.json` path.
pub mod Path;

/// Reads and parses `RecentlyOpened.json`.
pub mod Read;
