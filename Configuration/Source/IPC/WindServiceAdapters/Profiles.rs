//! # Mountain::IPC::WindServiceAdapters::Profiles: profile-state slice
//!
//! ## What this is
//!
//! Wind profile-state slice: every known profile (`all`), the `home`
//! directory and the active `profile` descriptor.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub all:Vec<serde_json::Value>,

	pub home:String,

	pub profile:serde_json::Value,
}
