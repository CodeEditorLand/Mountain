//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::InlineRequestOf: returns the request id recorded for an inline-completion list

/// Returns the request id recorded for an inline-completion list.
pub(crate) fn Fn(Handle: u32, PID: u64) -> Option<String> {
	LifecycleRegistry
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
		.InlineLists
		.get(&(Handle, PID))
		.and_then(|List| List.RequestID.clone())
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::super::{
	super::Types::Registry::TypesRegistryRow as Registry,
	Lifecycle::LifecycleRegistry::Const as LifecycleRegistry,
};
