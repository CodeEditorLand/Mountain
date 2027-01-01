//! # LibraryMountain::IPC::WindServiceAdapters::Types::Profiles: profile-state slice
//!
//! ## Contract
//!
//! - `TypesProfiles`: Wind profile-state slice carrying every known profile
//!   (`all`), the `home` directory and the active `profile` descriptor.
//! - `MUST` keep the serde field names as the wire keys (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Does not validate profiles; `all` and `profile` stay opaque JSON.

/// Wind profile-state slice.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypesProfiles {
	/// All known profiles as opaque JSON values.
	pub all: Vec<serde_json::Value>,

	/// Profile home directory.
	pub home: String,

	/// Active profile descriptor as opaque JSON.
	pub profile: serde_json::Value,
}

use serde::{Deserialize, Serialize};
