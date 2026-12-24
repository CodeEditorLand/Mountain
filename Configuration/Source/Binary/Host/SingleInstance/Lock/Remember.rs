//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Remember: record the owned lockfile
//!
//! ## Contract
//!
//! - `Fn(<LockPath>, <Token>)`: records the lockfile this process owns so
//!   `Release::Fn` can remove it later, replacing any previous record.
//!
//! ## Limits
//!
//! - In-memory only; no filesystem write.

/// Records the lockfile this process owns so `Release` can remove it later.
pub fn Fn(LockPath:PathBuf, Token:String) {
	*OwnedSlot::Fn().lock() = Some(Owned { Path:LockPath, Token });
}

use std::path::PathBuf;

use super::State::Owned::Struct as Owned;
use super::State::OwnedSlot;
