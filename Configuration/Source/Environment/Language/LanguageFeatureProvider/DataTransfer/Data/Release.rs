//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::Release: leaf

/// Removes every entry recorded for `RequestId`.
pub(crate) fn Fn(RequestId:u64) {
	let mut Registry = FileDataRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.retain(|(EntryRequestId, _), _| *EntryRequestId != RequestId);
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::super::State::FileDataRegistry::Const as FileDataRegistry;
