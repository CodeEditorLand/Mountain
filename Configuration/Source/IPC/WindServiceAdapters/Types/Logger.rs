//! # LibraryMountain::IPC::WindServiceAdapters::Types::Logger: logger resource entry
//!
//! ## Contract
//!
//! - `TypesLogger`: one registered logger entry carrying the `resource` JSON
//!   value inside Wind's log registry payload.
//! - `MUST` keep `resource` as the serde wire key (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Does not interpret or validate `resource`; it stays opaque JSON.

/// One registered logger entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypesLogger {
	/// Opaque logger resource payload.
	pub resource: serde_json::Value,
}

use serde::{Deserialize, Serialize};
