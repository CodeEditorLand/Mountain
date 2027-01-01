//! # LibraryMountain::RPC::Service::Commands::Command: command definition DTO
//!
//! ## Contract
//!
//! - `Struct { id, title, description }`: serializable command definition with
//!   required `id` and `title` and optional `description`.
//! - `MUST` serialize field names verbatim as `id`, `title` and `description`:
//!   the derived `Serialize`/`Deserialize` is a wire contract (mechanism:
//!   derive).
//!
//! ## Limits
//!
//! - Does not validate that `id` or `title` is non-empty.
//! - Holds no behaviour: it is a plain data struct.

/// Command definition: identifies a registered command by id, title, and
/// optional description.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandsCommandRow {
	/// Command identifier.
	pub id: String,

	/// Command title.
	pub title: String,

	/// Optional command description.
	pub description: Option<String>,
}

use serde::{Deserialize, Serialize};
