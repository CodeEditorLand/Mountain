//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::Reconcile: leaf

/// Removes every provider, session and inline list whose handle is no longer
/// present in the live provider registration map.
pub(crate) fn Fn(IsRegistered:impl Fn(u32) -> bool) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.Providers.retain(|Handle, _| IsRegistered(*Handle));

	Registry.Sessions.retain(|(Handle, ..), _| IsRegistered(*Handle));

	Registry.InlineLists.retain(|(Handle, _), _| IsRegistered(*Handle));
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
