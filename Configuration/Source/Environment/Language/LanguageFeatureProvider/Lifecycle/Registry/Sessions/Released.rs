//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::Released: leaf

/// Marks a session `Released` and removes it.
pub(crate) fn Fn(Handle:u32, Kind:Kind, SessionId:Option<u64>) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Some(SessionId) = SessionId else {
		return;
	};

	if let Some(mut Session) =
		Registry.Sessions.remove(&(Handle, Kind, SessionId))
	{
		Session.Phase = Phase::Released;
	}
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
use super::super::super::Types::Registry::Struct as Registry;
use super::super::Lifecycle::LifecycleRegistry::Const as LifecycleRegistry;
use self::Fn as Released;
