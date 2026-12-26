//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::Release: leaf

/// Removes every entry recorded for `RequestID`.
pub(crate) fn Fn(RequestID:u64) {

	let mut Registry = FileDataRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.retain(|(EntryRequestID, _), _| *EntryRequestID != RequestID);
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::Value;

use super::super::State::FileDataRegistry::Const as FileDataRegistry;
