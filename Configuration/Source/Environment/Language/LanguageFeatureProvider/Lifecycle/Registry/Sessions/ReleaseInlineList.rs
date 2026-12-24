//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Sessions::ReleaseInlineList: leaf

/// Marks an inline-completion list `Released` and removes it together with its
/// session entry.
pub(crate) fn Fn(Handle:u32, Pid:u64) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if let Some(mut List) = Registry.InlineLists.remove(&(Handle, Pid)) {
		List.Phase = Phase::Released;
	}

	Registry.Sessions.remove(&(Handle, Kind::InlineCompletion, Pid));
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
use super::super::super::Types::Registry::Struct as Registry;
use super::super::Lifecycle::LifecycleRegistry::Const as LifecycleRegistry;
use super::Released::Fn as Released;
