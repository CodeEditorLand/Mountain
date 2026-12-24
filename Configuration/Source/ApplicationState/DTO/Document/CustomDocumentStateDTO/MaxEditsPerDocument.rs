//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxEditsPerDocument: MaxEditsPerDocument

/// Maximum number of edits to track per document
pub(crate) const Const:usize = 1000;

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
