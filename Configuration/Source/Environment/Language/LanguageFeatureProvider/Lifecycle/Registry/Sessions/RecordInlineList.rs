//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::RecordInlineList: leaf

/// Records an inline-completion list under `(handle, pid)` with the request id
/// that produced it.
pub(crate) fn Fn(Handle:u32, Pid:u64, RequestId:Option<String>) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if !Registry.Providers.contains_key(&Handle) {
		Registry.Providers.insert(
			Handle,
			Provider {
				Kind:Kind::InlineCompletion,
				Phase:Phase::ProviderRegistered,
				SessionCount:0,
			},
		);
	}

	Registry.InlineLists.insert(
		(Handle, Pid),
		InlineList { Phase:Phase::ItemProvided, RequestId },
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
use super::super::super::Types::InlineList::Struct as InlineList;
use super::super::super::Types::Registry::Struct as Registry;
use super::super::Lifecycle::LifecycleRegistry::Const as LifecycleRegistry;
use super::super::Lifecycle::ProviderRegistered::Fn as ProviderRegistered;
