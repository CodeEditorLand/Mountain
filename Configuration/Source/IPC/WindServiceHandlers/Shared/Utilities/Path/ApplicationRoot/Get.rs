//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get: read root
//!
//! ## Contract
//!
//! - `Fn() -> Option<String>`: returns a clone of the cached static application
//!   root, or `None` until `Set::Fn` has run.
//!
//! ## Limits
//!
//! - Does not compute a default path; an unset slot stays `None`.

/// Returns the cached static application root, or `None` when unset.
pub fn Fn() -> Option<String> { super::Root.get().cloned() }
