//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::ProviderRegistered: leaf

/// Records a provider registration and clears stale sessions for the handle.
pub(crate) fn Fn(Handle:u32, Kind:Kind) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.Sessions.retain(|(SessionHandle, ..), _| *SessionHandle != Handle);

	Registry.InlineLists.retain(|(ListHandle, _), _| *ListHandle != Handle);

	Registry.Providers.insert(
		Handle,
		Provider { Kind, Phase:Phase::ProviderRegistered, SessionCount:0 },
	);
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
use self::Fn as ProviderRegistered;
