//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::ProviderUnregistered: removes a provider and every session and inline list it owns

/// Removes a provider and every session and inline list it owns.
pub(crate) fn Fn(Handle: u32) {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	Registry.Providers.remove(&Handle);

	Registry.Sessions = std::mem::take(&mut Registry.Sessions)
		.into_iter()
		.filter(|((SessionHandle, ..), _)| *SessionHandle != Handle)
		.collect();

	Registry.InlineLists = std::mem::take(&mut Registry.InlineLists)
		.into_iter()
		.filter(|((ListHandle, _), _)| *ListHandle != Handle)
		.collect();
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::{
	super::super::Types::Registry::TypesRegistryRow as Registry,
	LifecycleRegistry::Const as LifecycleRegistry,
};
