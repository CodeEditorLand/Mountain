//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::ProviderUnregistered: leaf

/// Removes a provider and every session and inline list it owns.
pub(crate) fn Fn(Handle:u32) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.Providers.remove(&Handle);

	Registry.Sessions.retain(|(SessionHandle, ..), _| *SessionHandle != Handle);

	Registry.InlineLists.retain(|(ListHandle, _), _| *ListHandle != Handle);
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::super::super::Types::Registry::Struct as Registry;
use super::LifecycleRegistry::Const as LifecycleRegistry;
