//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::GetEditCount: GetEditCount

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct;

impl Struct {
	/// Returns the count of edits tracked for this document.
	pub fn GetEditCount(&self) -> usize { self.Edits.len() }
}
