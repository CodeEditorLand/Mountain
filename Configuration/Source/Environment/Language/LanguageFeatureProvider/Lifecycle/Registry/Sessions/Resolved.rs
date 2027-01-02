//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::Resolved: marks a session `Resolved`

/// Marks a session `Resolved`.
pub(crate) fn Fn(Handle: u32, Kind: Kind, SessionID: Option<u64>) {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	let Some(SessionID) = SessionID else {
		return;
	};

	if let Some(Session) = Registry.Sessions.get_mut(&(Handle, Kind, SessionID))
	{
		Session.Phase = Phase::Resolved;
	}
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::super::{
	super::Types::{
		Kind::TypesKindEnum as Kind,
		Phase::TypesPhaseEnum as Phase,
		Registry::TypesRegistryRow as Registry,
		Session::TypesSession as Session,
	},
	Lifecycle::LifecycleRegistry::Const as LifecycleRegistry,
};
use self::Fn as Resolved;
