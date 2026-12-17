//! # Mountain::IPC::WindServiceAdapters::OSInfo: minimal OS slice
//!
//! ## What this is
//!
//! Minimal OS slice surfaced to Wind: the release / OS identifier string.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub release:String,
}
