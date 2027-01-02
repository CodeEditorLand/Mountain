//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::RecordInlineList: records an inline-completion list under `(handle, pid)` with the request id that produced it

/// Records an inline-completion list under `(handle, pid)` with the request id
/// that produced it.
pub(crate) fn Fn(Handle: u32, PID: u64, RequestID: Option<String>) {
	let mut Registry =
		LifecycleRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	if !Registry.Providers.contains_key(&Handle) {
		Registry.Providers.insert(
			Handle,
			Provider {
				Kind: Kind::InlineCompletion,
				Phase: Phase::ProviderRegistered,
				SessionCount: 0,
			},
		);
	}

	Registry.InlineLists.insert(
		(Handle, PID),
		InlineList { Phase: Phase::ItemProvided, RequestID },
	);
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::super::{
	super::Types::{
		InlineList::TypesInlineList as InlineList,
		Kind::TypesKindEnum as Kind,
		Phase::TypesPhaseEnum as Phase,
		Provider::TypesProvider as Provider,
		Registry::TypesRegistryRow as Registry,
	},
	Lifecycle::{
		LifecycleRegistry::Const as LifecycleRegistry,
		ProviderRegistered::Fn as ProviderRegistered,
	},
};
