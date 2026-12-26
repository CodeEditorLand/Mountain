//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::Hold: leaf

/// Returns a guard that releases `RequestID`'s cached file data on drop.
pub(crate) fn Fn(RequestID:u64) -> RequestGuard { RequestGuard { RequestID } }

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::Value;

use super::RequestGuard::Struct as RequestGuard;
