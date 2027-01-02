//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::ImplDrop: `Drop` for `RequestGuard`

impl Drop for RequestGuard {
	fn drop(&mut self) { Release(self.RequestID); }
}

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::{
	super::Data::Release::Fn as Release,
	RequestGuard::GuardRequestGuardRow as RequestGuard,
};
