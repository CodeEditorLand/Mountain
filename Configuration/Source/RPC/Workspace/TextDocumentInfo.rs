//! # Mountain::RPC::Workspace::TextDocumentInfo: document metadata DTO
//!
//! ## What this is
//!
//! Open-document metadata DTO carrying `uri`, `version` and `language_id`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.
use serde::{Deserialize, Serialize};

/// Open document metadata: carries URI, version, and language ID for an open
/// document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub uri:String,

	pub version:i32,

	pub language_id:String,
}
