//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::EnsureProvider: leaf

/// Ensures a provider entry exists without clearing sessions.
pub(crate) fn Fn(Handle:u32, Kind:Kind) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	// A handle reused for a different provider kind (an RPC-boundary
	// re-registration) replaces the stale entry and its sessions/lists.
	let KindChanged = Registry
		.Providers
		.get(&Handle)
		.is_some_and(|Provider| Provider.Kind != Kind);

	if KindChanged {
		Registry
			.Sessions
			.retain(|(SessionHandle, ..), _| *SessionHandle != Handle);

		Registry.InlineLists.retain(|(ListHandle, _), _| *ListHandle != Handle);

		Registry.Providers.remove(&Handle);
	}

	Registry.Providers.entry(Handle).or_insert(Provider {
		Kind,
		Phase:Phase::ProviderRegistered,
		SessionCount:0,
	});
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::super::super::Types::Phase::Enum as Phase;
use super::super::super::Types::Kind::Enum as Kind;
use super::super::super::Types::Provider::Struct as Provider;
use super::super::super::Types::Registry::Struct as Registry;
use super::LifecycleRegistry::Const as LifecycleRegistry;
use super::ProviderRegistered::Fn as ProviderRegistered;
