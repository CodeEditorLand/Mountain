//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::LocalhostURL::Get: read URL
//!
//! ## Contract
//!
//! - `Fn() -> Option<String>`: returns a clone of the cached localhost plugin
//!   base URL, or `None` until `Set::Fn` has run.
//!
//! ## Limits
//!
//! - Does not compute a default URL; an unset slot stays `None`.

/// Returns the cached localhost plugin base URL, or `None` when unset.
pub fn Fn() -> Option<String> { super::URL.get().cloned() }
