//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::State::FileKey: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
/// One cached file-data entry keyed by `(requestId, dataId)`.
pub(in crate::Environment::Language::LanguageFeatureProvider::DataTransfer) type Type = (u64, String);
