//! # LibraryMountain::IPC::WindServiceAdapters::Types::FileToOpenOrCreate: open/create URI
//!
//! ## Contract
//!
//! - `TypesFileToOpenOrCreate`: one file URI scheduled for open or create, carried inside
//!   `WindDesktopConfiguration::WindServiceAdaptersWindDesktopConfiguration::files_to_open_or_create`.
//! - `MUST` keep `file_uri` as the serde wire key (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Does not carry an open-versus-create flag; the consumer decides.

/// One file URI scheduled for open or create.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypesFileToOpenOrCreate {
	/// URI of the file to open or create.
	pub file_uri: String,
}

use serde::{Deserialize, Serialize};
