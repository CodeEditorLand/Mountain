//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::MaxSidecarIdentifierLength: MaxSidecarIdentifierLength

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;

/// Maximum length for SideCarIdentifier string
pub(crate) const Const:usize = 128;
