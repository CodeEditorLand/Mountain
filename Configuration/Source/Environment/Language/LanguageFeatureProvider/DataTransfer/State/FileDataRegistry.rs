//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::State::FileDataRegistry: leaf

/// The process-local paste/drop file-data cache.
pub(crate) static Const:LazyLock<Mutex<BTreeMap<FileKey, Vec<u8>>>> =
	LazyLock::new(|| Mutex::new(BTreeMap::new()));

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::Value;

use super::FileKey::Type as FileKey;
