//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxSidecarIdentifierLength: MaxSidecarIdentifierLength

/// Maximum length for SideCarIdentifier string
pub(crate) const Const:usize = 128;

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
