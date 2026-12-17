//! # Mountain::IPC::WindServiceHandlers::Utilities::LocalhostURL::Set
//!
//! ## What this is
//!
//! Sets the localhost plugin base URL once, at startup.
//!
//! ## What it refuses
//!
//! - A second write: the one-time slot ignores it.

pub fn Fn(URL:String) { let _ = super::URL.set(URL); }
