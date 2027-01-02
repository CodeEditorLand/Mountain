//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::ReleaseInlineList: marks an inline-completion list `Released` and removes it together with its session entry

/// Marks an inline-completion list `Released` and removes it together with its
/// session entry.
pub(crate) fn Fn(Handle: u32, PID: u64) {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	if let Some(mut List) = Registry.InlineLists.remove(&(Handle, PID)) {
		List.Phase = Phase::Released;
	}

	Registry.Sessions.remove(&(Handle, Kind::InlineCompletion, PID));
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
			Registry::TypesRegistryRow as Registry,
		},
		Lifecycle::LifecycleRegistry::Const as LifecycleRegistry,
	},
	Released::Fn as Released,
};
