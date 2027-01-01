//! # LibraryMountain::Binary::Host::SingleInstance::Lock::State::Owned: owned lockfile
//!
//! ## Contract
//!
//! - `StateOwned`: lockfile path and handshake token currently owned by this
//!   process.
//!
//! ## Limits
//!
//! - In-memory only.

/// The lockfile currently owned by this process.
pub(crate) struct StateOwned {
	pub(crate) Path: PathBuf,

	pub(crate) Token: String,
}

use std::path::PathBuf;
