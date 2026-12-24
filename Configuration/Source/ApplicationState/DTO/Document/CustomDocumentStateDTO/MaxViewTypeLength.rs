//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxViewTypeLength: MaxViewTypeLength

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;

/// Maximum length for ViewType string to prevent allocation attacks
pub(super) const Const:usize = 256;
