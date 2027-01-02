//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::State::FileDataRegistry: the process-local paste/drop file-data cache

/// The process-local paste/drop file-data cache.
pub(crate) static Const: LazyLock<
	Mutex<bbtree::unsync::BBTreeMap<FileKey, Vec<u8>>>,
> = LazyLock::new(|| Mutex::new(bbtree::unsync::BBTreeMap::new()));

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::FileKey::StateFileKey as FileKey;
