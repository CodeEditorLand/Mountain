//! # LibraryMountain::RPC::Service::Workspace::TextDocumentInfo: document metadata DTO
//!
//! ## Contract
//!
//! - `WorkspaceTextDocumentInfoRowType`: serializable open-document metadata
//!   carrying `uri`, `version` and `language_id`.
//! - `MUST` round-trip through `serde` unchanged: every field is serialized.
//!
//! ## Limits
//!
//! - Does not validate the URI or the language identifier.
//! - Does not track document contents or changes.

/// Open document metadata: carries URI, version, and language ID for an open
/// document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceTextDocumentInfoRowType {
	/// Document URI.
	pub uri: String,

	/// Document version number.
	pub version: i32,

	/// Language identifier of the document.
	pub language_id: String,
}

use serde::{Deserialize, Serialize};
