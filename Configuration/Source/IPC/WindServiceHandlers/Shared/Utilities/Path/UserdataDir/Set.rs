//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Set: one-time userdata directory write
//!
//! ## Contract
//!
//! - `Fn(Path: String)`: stores `Path` as the userdata base directory in the
//!   `OnceLock` `super::Base::Const`.
//! - `MUST` keep the first stored path: later calls are ignored.
//!
//! ## Limits
//!
//! - Does not validate that the path exists or is writable.
//! - Does not report whether this call set the value or lost the race.

/// Stores `Path` in the one-time userdata directory slot, ignoring a second
/// write.
pub fn Fn(Path: String) { let _ = super::Base::Const.set(Path); }
