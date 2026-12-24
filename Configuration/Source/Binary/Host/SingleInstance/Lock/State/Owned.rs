//! # LibraryMountain::Binary::Host::SingleInstance::Lock::State::Owned: owned lockfile
//!
//! ## Contract
//!
//! - `Struct`: lockfile path and handshake token currently owned by this
//!   process.
//!
//! ## Limits
//!
//! - In-memory only.

use std::path::PathBuf;

/// The lockfile currently owned by this process.
pub(crate) struct Struct {
	pub(crate) Path:PathBuf,

	pub(crate) Token:String,
}
