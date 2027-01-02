//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::RequestGuard: drop guard that releases one request's cached file data

/// Drop guard that releases one request's cached file data.
pub(crate) struct GuardRequestGuardRow {
	/// Request id whose entries are released on drop.
	pub(crate) RequestID: u64,
}

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
