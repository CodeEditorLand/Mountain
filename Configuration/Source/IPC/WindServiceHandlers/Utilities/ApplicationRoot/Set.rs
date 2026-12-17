//! # Mountain::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Set
//!
//! ## What this is
//!
//! Sets the static application root path once, at startup.
//!
//! ## What it refuses
//!
//! - A second write: the one-time slot ignores it.

pub fn Fn(Path:String) { let _ = super::Root.set(Path); }
