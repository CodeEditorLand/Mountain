//! # LibraryMountain::IPC::WindServiceAdapters::Types::OSInfo: minimal OS slice
//!
//! ## Contract
//!
//! - `TypesOSInfo`: serializable OS slice carrying the `release` identifier string
//!   surfaced to Wind.
//! - `MUST` keep `release` as the serde wire key (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Carries no version, kernel or platform detail beyond one string.

/// Minimal OS slice surfaced to Wind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypesOSInfo {

	/// OS identifier string, for example `macos`; the adapter sets it from
	/// `std::env::consts::OS`.
	pub release:String,
}

use serde::{Deserialize, Serialize};
