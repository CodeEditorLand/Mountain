//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::Release: removes every entry recorded for `RequestID`

/// Removes every entry recorded for `RequestID`.
pub(crate) fn Fn(RequestID: u64) {
	let mut Registry =
		FileDataRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	*Registry = std::mem::take(&mut *Registry)
		.into_iter()
		.filter(|((EntryRequestID, _), _)| *EntryRequestID != RequestID)
		.collect();
}

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::super::State::FileDataRegistry::Const as FileDataRegistry;
