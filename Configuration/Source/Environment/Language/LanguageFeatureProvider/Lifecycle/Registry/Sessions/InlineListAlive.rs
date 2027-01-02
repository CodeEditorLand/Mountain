//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::InlineListAlive: returns whether an inline-completion list is still alive

/// Returns whether an inline-completion list is still alive.
pub(crate) fn Fn(Handle: u32, PID: u64) -> bool {
	let Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	Registry.InlineLists.contains_key(&(Handle, PID))
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::super::{
	super::Types::Registry::TypesRegistryRow as Registry,
	Lifecycle::LifecycleRegistry::Const as LifecycleRegistry,
};
