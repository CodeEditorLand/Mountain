//! # Mountain::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Get
//!
//! ## What this is
//!
//! Returns the cached static application root path.
//!
//! ## What it refuses
//!
//! - Nothing: returns `None` until `Set` has been called.

pub fn Fn() -> Option<String> { super::Root.get().cloned() }
