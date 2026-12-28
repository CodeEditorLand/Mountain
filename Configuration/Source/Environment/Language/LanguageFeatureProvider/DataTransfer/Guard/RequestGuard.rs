//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::RequestGuard: leaf

/// Drop guard that releases one request's cached file data.
pub(crate) struct Struct {

	/// Request id whose entries are released on drop.
	pub(crate) RequestID:u64,
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::Value;
