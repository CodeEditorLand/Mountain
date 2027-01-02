//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::ProviderRegistered: records a provider registration and clears stale sessions for the handle

/// Records a provider registration and clears stale sessions for the handle.
pub(crate) fn Fn(Handle: u32, Kind: Kind) {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	Registry.Sessions = std::mem::take(&mut Registry.Sessions)
		.into_iter()
		.filter(|((SessionHandle, ..), _)| *SessionHandle != Handle)
		.collect();

	Registry.InlineLists = std::mem::take(&mut Registry.InlineLists)
		.into_iter()
		.filter(|((ListHandle, _), _)| *ListHandle != Handle)
		.collect();

	Registry.Providers.insert(
		Handle,
		Provider { Kind, Phase: Phase::ProviderRegistered, SessionCount: 0 },
	);
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::{
	super::super::Types::{
		Kind::TypesKindEnum as Kind,
		Phase::TypesPhaseEnum as Phase,
		Provider::TypesProvider as Provider,
		Registry::TypesRegistryRow as Registry,
	},
	LifecycleRegistry::Const as LifecycleRegistry,
};
use self::Fn as ProviderRegistered;
