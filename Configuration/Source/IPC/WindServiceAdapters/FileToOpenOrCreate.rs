//! # Mountain::IPC::WindServiceAdapters::FileToOpenOrCreate
//!
//! ## What this is
//!
//! One file URI scheduled for open or create, carried inside
//! `WindDesktopConfiguration::Struct::files_to_open_or_create`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub file_uri:String,
}
