//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::New: New

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxViewTypeLength::Const as MaxViewTypeLength;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxSidecarIdentifierLength::Const as MaxSidecarIdentifierLength;

impl Struct {
	/// Creates a new `Struct` with validation.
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
}
