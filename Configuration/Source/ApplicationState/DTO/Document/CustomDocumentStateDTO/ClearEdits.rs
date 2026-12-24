//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::ClearEdits: ClearEdits

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct;

impl Struct {
	/// Clears all edit history for this document.
	pub fn ClearEdits(&mut self) { self.Edits.clear(); }
}
