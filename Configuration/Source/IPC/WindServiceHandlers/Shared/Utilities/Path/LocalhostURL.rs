//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::LocalhostURL: plugin URL
//!
//! ## Contract
//!
//! - `URL` is a `OnceLock<String>` holding the localhost plugin base URL (`http://localhost:<port>`);
//!   `Get::Fn() -> Option<String>` reads it and `Set::Fn(String)` writes it
//!   once.
//! - `MUST` keep the first write: a later `Set` is ignored (mechanism:
//!   `OnceLock::set`).
//!
//! ## Limits
//!
//! - Nothing at this level beyond the slot; `Get` returns `None` until `Set`
//!   has run.
//!
//! Cohesive mechanism: `URL` is the shared one-time slot read by `Get` and
//! written by `Set`.

/// The cached localhost plugin base URL.
pub(crate) static URL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Returns the cached localhost plugin base URL, if set.
pub mod Get;

/// Sets the localhost plugin base URL once.
pub mod Set;
