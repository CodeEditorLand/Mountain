//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::LocalhostURL::Set: write URL
//!
//! ## Contract
//!
//! - `Fn(URL: String)`: stores `URL` in `super::URL` once.
//! - `MUST` keep the first write: a later call is ignored (mechanism:
//!   `OnceLock::set`).
//!
//! ## Limits
//!
//! - Returns nothing; the caller cannot tell whether the write won.

/// Stores the localhost plugin base URL once; a later call is ignored.
pub fn Fn(URL: String) { let _ = super::URL.set(URL); }
