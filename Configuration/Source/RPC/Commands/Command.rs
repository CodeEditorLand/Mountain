//! # Mountain::RPC::Commands::Command: command definition DTO
//!
//! ## What this is
//!
//! Command definition DTO identifying a registered command by `id`, `title`
//! and optional `description`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.
use serde::{Deserialize, Serialize};

/// Command definition: identifies a registered command by id, title, and
/// optional description.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub id:String,

	pub title:String,

	pub description:Option<String>,
}
