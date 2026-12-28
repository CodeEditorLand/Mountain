//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::InlineListAlive: leaf

/// Returns whether an inline-completion list is still alive.
pub(crate) fn Fn(Handle:u32, PID:u64) -> bool {

	let Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	Registry.InlineLists.contains_key(&(Handle, PID))
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use Common::LanguageFeature::DTO::ProviderType;

use serde_json::Value;

use crate::dev_log;

use super::super::{
	super::Types::Registry::Struct as Registry,
	Lifecycle::LifecycleRegistry::Const as LifecycleRegistry,
};
