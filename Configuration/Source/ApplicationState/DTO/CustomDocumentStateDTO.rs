//! # Mountain::ApplicationState::DTO::CustomDocumentStateDTO: custom editor document state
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

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use url::Url;
use Common::Utility::URLSerializationHelper;

/// Maximum length for ViewType string to prevent allocation attacks
const MaxViewTypeLength:usize = 256;

/// Maximum length for SideCarIdentifier string
const MaxSidecarIdentifierLength:usize = 128;

/// Maximum number of edits to track per document
const MaxEditsPerDocument:usize = 1000;

/// Holds the state for a document handled by a custom editor, tracked in
/// `ApplicationState`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CustomDocumentStateDTO {
	/// The URI of the document resource being edited.
	#[serde(rename = "uri", with = "URLSerializationHelper")]
	pub URI:Url,

	/// The view type of the custom editor responsible for this document.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ViewType:String,

	/// The identifier of the sidecar process where the custom editor provider
	/// lives.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub SideCarIdentifier:String,

	/// A flag indicating if the document is currently editable by the user.
	pub IsEditable:bool,

	/// An optional identifier for a backup copy of the file's content.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub BackupIdentifier:Option<String>,

	/// A map to store edit history or other versioning information.
	/// In a real implementation, this might hold a more structured edit type.
	#[serde(skip_serializing_if = "HashMap::is_empty")]
	pub Edits:HashMap<u32, serde_json::Value>,
}

impl CustomDocumentStateDTO {
	/// Creates a new `CustomDocumentStateDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `ViewType` exceeds 256 bytes, `SideCarIdentifier`
	/// exceeds 128 bytes, or `URI` is empty.
	pub fn New(
		URI:Url,

		ViewType:String,

		SideCarIdentifier:String,

		IsEditable:bool,
	) -> Result<Self, String> {
		// Validate ViewType length
		if ViewType.len() > MaxViewTypeLength {
			return Err(format!(
				"ViewType exceeds maximum length of {} bytes",
				MaxViewTypeLength
			));
		}

		// Validate SideCarIdentifier length
		if SideCarIdentifier.len() > MaxSidecarIdentifierLength {
			return Err(format!(
				"SideCarIdentifier exceeds maximum length of {} bytes",
				MaxSidecarIdentifierLength
			));
		}

		// Ensure URI is not empty
		if URI.as_str().is_empty() {
			return Err("URI cannot be empty".to_string());
		}

		Ok(Self {
			BackupIdentifier:None,
			Edits:HashMap::new(),
			IsEditable,
			SideCarIdentifier,
			URI,
			ViewType,
		})
	}

	/// Adds an edit entry to the edits map with bounds checking.
	///
	/// # Errors
	///
	/// Returns an error when the map already holds 1,000 entries.
	pub fn AddEdit(
		&mut self,

		EditID:u32,

		EditData:serde_json::Value,
	) -> Result<(), String> {
		if self.Edits.len() >= MaxEditsPerDocument {
			return Err(format!(
				"Maximum edit limit of {} reached for document",
				MaxEditsPerDocument
			));
		}

		self.Edits.insert(EditID, EditData);

		Ok(())
	}

	/// Clears all edit history for this document.
	pub fn ClearEdits(&mut self) { self.Edits.clear(); }

	/// Returns the count of edits tracked for this document.
	pub fn GetEditCount(&self) -> usize { self.Edits.len() }
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Creating a DTO with a valid URI and short view type succeeds.
	#[test]
	fn test_creation_success() {
		let URI = Url::parse("file:///test/document.md").unwrap();

		let dto = CustomDocumentStateDTO::New(
			URI.clone(),
			"markdown.editor".to_string(),
			"sidecar-123".to_string(),
			true,
		);

		assert!(dto.is_ok());

		assert_eq!(dto.unwrap().ViewType, "markdown.editor");
	}

	/// A view type longer than 256 bytes is refused.
	#[test]
	fn test_invalid_view_type_length() {
		let URI = Url::parse("file:///test/document.md").unwrap();

		let LongViewType = "a".repeat(257);

		let dto = CustomDocumentStateDTO::New(
			URI,
			LongViewType,
			"sidecar-123".to_string(),
			true,
		);

		assert!(dto.is_err());
	}
}
