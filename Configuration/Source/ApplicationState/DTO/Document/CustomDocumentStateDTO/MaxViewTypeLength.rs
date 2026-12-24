//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxViewTypeLength: MaxViewTypeLength

/// Maximum length for ViewType string to prevent allocation attacks
pub(crate) const Const:usize = 256;

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
