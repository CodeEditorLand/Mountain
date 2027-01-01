//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO: custom editor document state
//!
//! ## Contract
//!
//! - `New(<URI>, <ViewType>, <SideCarIdentifier>, <IsEditable>) ->
//!   Result<CustomDocumentStateDTO, String>`: constructs a DTO with
//!   `BackupIdentifier` unset and an empty `Edits` map.
//! - `AddEdit(<EditID>, <EditData>) -> Result<(), String>`: inserts an edit
//!   while fewer than 1,000 entries are stored.
//! - `ClearEdits()` and `GetEditCount() -> usize`: clear and report the edit
//!   map.
//! - `MUST` serialise camelCase fields (`URI` as `uri`, `ViewType`,
//!   `SideCarIdentifier`, `IsEditable`, optional `BackupIdentifier`, `Edits`).
//! - Refuses `ViewType` over 256 bytes, `SideCarIdentifier` over 128 bytes, an
//!   empty `URI`, and an edit when `Edits` already holds 1,000 entries
//!   (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - `AddEdit` does not validate the edit payload or key; it only enforces the
//!   map entry count.

/// Holds the state for a document handled by a custom editor, tracked in
/// `ApplicationState`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DocumentCustomDocumentStateDTO {
	/// The URI of the document resource being edited.
	#[serde(rename = "uri", alias = "uRI", with = "URLSerializationHelper")]
	pub URI: Url,

	/// The view type of the custom editor responsible for this document.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ViewType: String,

	/// The identifier of the sidecar process where the custom editor provider
	/// lives.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub SideCarIdentifier: String,

	/// A flag indicating if the document is currently editable by the user.
	pub IsEditable: bool,

	/// An optional identifier for a backup copy of the file's content.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub BackupIdentifier: Option<String>,

	/// A map to store edit history or other versioning information.
	/// In a real implementation, this might hold a more structured edit type.
	#[serde(skip_serializing_if = "BBTreeMap::is_empty")]
	pub Edits: BBTreeMap<u32, serde_json::Value>,
}

mod MaxViewTypeLength;

mod MaxSidecarIdentifierLength;

mod MaxEditsPerDocument;

pub mod New;

pub mod AddEdit;

pub mod ClearEdits;

pub mod GetEditCount;

#[cfg(test)]
mod Test;

use serde::{Deserialize, Serialize};
use url::Url;
use Common::Utility::URLSerializationHelper;
use bbtree::unsync::BBTreeMap;
