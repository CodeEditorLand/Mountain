//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::InlineRequestOf: leaf

/// Returns the request id recorded for an inline-completion list.
pub(crate) fn Fn(Handle:u32, Pid:u64) -> Option<String> {
	let Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry
		.InlineLists
		.get(&(Handle, Pid))
		.and_then(|List| List.RequestId.clone())
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::super::super::Types::Registry::Struct as Registry;
use super::super::Lifecycle::LifecycleRegistry::Const as LifecycleRegistry;
