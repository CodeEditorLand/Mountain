//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::State::FileDataRegistry: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::FileKey::Type as FileKey;
/// The process-local paste/drop file-data cache.
pub(in crate::Environment::Language::LanguageFeatureProvider::DataTransfer) static Const:LazyLock<Mutex<BTreeMap<FileKey, Vec<u8>>>> =
	LazyLock::new(|| Mutex::new(BTreeMap::new()));
