//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxEditsPerDocument: MaxEditsPerDocument

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;

/// Maximum number of edits to track per document
pub(super) const Const:usize = 1000;
