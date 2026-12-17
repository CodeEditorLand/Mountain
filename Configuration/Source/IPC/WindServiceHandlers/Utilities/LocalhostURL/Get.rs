//! # Mountain::IPC::WindServiceHandlers::Utilities::LocalhostURL::Get
//!
//! ## What this is
//!
//! Returns the cached localhost plugin base URL.
//!
//! ## What it refuses
//!
//! - Nothing: returns `None` until `Set` has been called.

pub fn Fn() -> Option<String> { super::URL.get().cloned() }
