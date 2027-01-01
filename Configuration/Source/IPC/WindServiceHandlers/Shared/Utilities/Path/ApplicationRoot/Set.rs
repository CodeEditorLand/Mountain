//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Set: write root
//!
//! ## Contract
//!
//! - `Fn(Path: String)`: stores `Path` in `super::Root` once.
//! - `MUST` keep the first write: a later call is ignored (mechanism:
//!   `OnceLock::set`).
//!
//! ## Limits
//!
//! - Returns nothing; the caller cannot tell whether the write won.

/// Stores the static application root once; a later call is ignored.
pub fn Fn(Path: String) { let _ = super::Root.set(Path); }
