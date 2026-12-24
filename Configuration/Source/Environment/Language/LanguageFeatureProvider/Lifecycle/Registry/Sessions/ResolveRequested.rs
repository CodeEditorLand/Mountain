//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::ResolveRequested: leaf

/// Moves a session to `ResolveRequested`; returns `false` only when the
/// provider handle is not registered or its kind differs.
pub(crate) fn Fn(
	Handle:u32,

	Kind:Kind,

	SessionId:Option<u64>,
) -> bool {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Some(Provider) = Registry.Providers.get(&Handle) else {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested for unregistered provider handle {}",
			Handle
		);

		return false;
	};

	if Provider.Kind != Kind {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested with kind {:?} for provider handle {} registered as {:?}",
			Kind,
			Handle,
			Provider.Kind
		);

		return false;
	}

	let Some(SessionId) = SessionId else {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested without a session id for provider handle {}",
			Handle
		);

		return true;
	};

	let Session = Registry
		.Sessions
		.entry((Handle, Kind, SessionId))
		.or_insert(Session { ItemCount:0, Phase:Phase::ResolveRequested });

	if Session.Phase == Phase::ItemProvided || Session.Phase == Phase::Resolved
	{
		Session.Phase = Phase::ResolveRequested;
	} else if Session.Phase != Phase::ResolveRequested {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested from unexpected phase {:?} for handle {} session {}",
			Session.Phase,
			Handle,
			SessionId
		);

		Session.Phase = Phase::ResolveRequested;
	}

	true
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
use super::super::super::Types::Session::Struct as Session;
use super::super::super::Types::Provider::Struct as Provider;
use super::super::super::Types::Registry::Struct as Registry;
use super::super::Lifecycle::LifecycleRegistry::Const as LifecycleRegistry;
use self::Fn as ResolveRequested;
use super::Resolved::Fn as Resolved;
