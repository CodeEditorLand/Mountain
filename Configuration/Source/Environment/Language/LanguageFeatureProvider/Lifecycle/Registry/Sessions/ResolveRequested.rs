//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::ResolveRequested: moves a session to `ResolveRequested`; returns `false` only when the provider handle is not registered or its kind differs

/// Moves a session to `ResolveRequested`; returns `false` only when the
/// provider handle is not registered or its kind differs.
pub(crate) fn Fn(Handle: u32, Kind: Kind, SessionID: Option<u64>) -> bool {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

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

	let Some(SessionID) = SessionID else {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested without a session id for provider handle {}",
			Handle
		);

		return true;
	};

	let Session = Registry
		.Sessions
		.entry((Handle, Kind, SessionID))
		.or_insert(Session { ItemCount: 0, Phase: Phase::ResolveRequested });

	if Session.Phase == Phase::ItemProvided || Session.Phase == Phase::Resolved
	{
		Session.Phase = Phase::ResolveRequested;
	} else if Session.Phase != Phase::ResolveRequested {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested from unexpected phase {:?} for handle {} session {}",
			Session.Phase,
			Handle,
			SessionID
		);

		Session.Phase = Phase::ResolveRequested;
	}

	true
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::{
	super::{
		super::Types::{
			Kind::TypesKindEnum as Kind,
			Phase::TypesPhaseEnum as Phase,
			Provider::TypesProvider as Provider,
			Registry::TypesRegistryRow as Registry,
			Session::TypesSession as Session,
		},
		Lifecycle::LifecycleRegistry::Const as LifecycleRegistry,
	},
	Resolved::Fn as Resolved,
};
use self::Fn as ResolveRequested;
