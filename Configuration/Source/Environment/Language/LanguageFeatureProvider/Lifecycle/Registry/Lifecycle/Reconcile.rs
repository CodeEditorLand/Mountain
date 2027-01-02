//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::Reconcile: removes every provider, session and inline list whose handle is no longer present in the live provider registration map

/// Removes every provider, session and inline list whose handle is no longer
/// present in the live provider registration map.
pub(crate) fn Fn(IsRegistered: impl Fn(u32) -> bool) {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	Registry.Providers = std::mem::take(&mut Registry.Providers)
		.into_iter()
		.filter(|(Handle, _)| IsRegistered(*Handle))
		.collect();

	Registry.Sessions = std::mem::take(&mut Registry.Sessions)
		.into_iter()
		.filter(|((Handle, ..), _)| IsRegistered(*Handle))
		.collect();

	Registry.InlineLists = std::mem::take(&mut Registry.InlineLists)
		.into_iter()
		.filter(|((Handle, _), _)| IsRegistered(*Handle))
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
