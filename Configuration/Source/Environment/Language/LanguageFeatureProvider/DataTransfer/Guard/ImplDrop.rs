//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::ImplDrop: leaf

impl Drop for RequestGuard {
	fn drop(&mut self) { Release(self.RequestId); }
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::super::Data::Release::Fn as Release;
use super::RequestGuard::Struct as RequestGuard;
