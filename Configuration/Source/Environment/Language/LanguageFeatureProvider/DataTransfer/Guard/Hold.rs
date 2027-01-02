//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::Hold: returns a guard that releases `RequestID`'s cached file data on drop

/// Returns a guard that releases `RequestID`'s cached file data on drop.
pub(crate) fn Fn(RequestID: u64) -> RequestGuard { RequestGuard { RequestID } }

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::RequestGuard::GuardRequestGuardRow as RequestGuard;
