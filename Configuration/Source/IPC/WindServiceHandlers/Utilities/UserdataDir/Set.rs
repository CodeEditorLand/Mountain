//! # Mountain::IPC::WindServiceHandlers::Utilities::UserdataDir::Set
//!
//! ## What this is
//!
//! Sets the userdata base directory once, from Tauri's `PathResolver`.
//!
//! ## What it refuses
//!
//! - A second write: the one-time slot ignores it.

pub fn Fn(Path:String) { let _ = super::Base::Const.set(Path); }
