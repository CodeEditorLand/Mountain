//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::State::FileKey: one cached file-data entry keyed by `(requestId, dataId)`

/// One cached file-data entry keyed by `(requestId, dataId)`.
pub(crate) type StateFileKey = (u64, String);

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
