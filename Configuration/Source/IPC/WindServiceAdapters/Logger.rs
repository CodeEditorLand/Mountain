//! # Mountain::IPC::WindServiceAdapters::Logger: logger resource URI
//!
//! ## What this is
//!
//! Single registered logger: resource URI inside Wind's log registry payload.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub resource:serde_json::Value,
}
