//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::Resolve: returns the bytes recorded for `(RequestID, DataID)`

/// Returns the bytes recorded for `(RequestID, DataID)`.
pub(crate) fn Fn(RequestID: u64, DataID: &str) -> Option<Vec<u8>> {
	let Registry =
		FileDataRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	Registry.get(&(RequestID, DataID.to_string())).cloned()
}

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::super::State::FileDataRegistry::Const as FileDataRegistry;
