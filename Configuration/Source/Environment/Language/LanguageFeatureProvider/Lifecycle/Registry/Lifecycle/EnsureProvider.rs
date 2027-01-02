//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::EnsureProvider: ensures a provider entry exists without clearing sessions

/// Ensures a provider entry exists without clearing sessions.
pub(crate) fn Fn(Handle: u32, Kind: Kind) {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	// A handle reused for a different provider kind (an RPC-boundary
	// re-registration) replaces the stale entry and its sessions/lists.
	let KindChanged = Registry
		.Providers
		.get(&Handle)
		.is_some_and(|Provider| Provider.Kind != Kind);

	if KindChanged {
		Registry.Sessions = std::mem::take(&mut Registry.Sessions)
			.into_iter()
			.filter(|((SessionHandle, ..), _)| *SessionHandle != Handle)
			.collect();

		Registry.InlineLists = std::mem::take(&mut Registry.InlineLists)
			.into_iter()
			.filter(|((ListHandle, _), _)| *ListHandle != Handle)
			.collect();

		Registry.Providers.remove(&Handle);
	}

	Registry.Providers.entry(Handle).or_insert(Provider {
		Kind,
		Phase: Phase::ProviderRegistered,
		SessionCount: 0,
	});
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
	ProviderRegistered::Fn as ProviderRegistered,
};
