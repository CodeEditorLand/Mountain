//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot: static root
//!
//! ## Contract
//!
//! - `Root` is a `OnceLock<String>` holding the `/Static/Application/` -> Sky
//!   Target real path; `Get::Fn() -> Option<String>` reads it and
//!   `Set::Fn(String)` writes it once.
//! - `MUST` keep the first write: a later `Set` is ignored (mechanism:
//!   `OnceLock::set`).
//!
//! ## Limits
//!
//! - Nothing at this level beyond the slot; `Get` returns `None` until `Set`
//!   has run.
//!
//! Cohesive mechanism: `Root` is the shared one-time slot read by `Get` and
//! written by `Set`.

/// The cached real path of `/Static/Application/`.
pub(crate) static Root: std::sync::OnceLock<String> =
	std::sync::OnceLock::new();

/// Returns the cached static application root, if set.
pub mod Get;

/// Sets the static application root once.
pub mod Set;
