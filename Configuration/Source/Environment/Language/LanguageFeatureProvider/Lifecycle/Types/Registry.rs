//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Registry: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::Kind::Enum as Kind;
use super::Session::Struct as Session;
use super::Provider::Struct as Provider;
use super::InlineList::Struct as InlineList;
/// The process-local lifecycle registry.
#[derive(Default)]
pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) struct Struct {
	/// Registered providers by handle.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) Providers:BTreeMap<u32, Provider>,

	/// Sessions by `(handle, kind, sessionId)`.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) Sessions:BTreeMap<(u32, Kind, u64), Session>,

	/// Inline-completion lists by `(handle, pid)`.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) InlineLists:BTreeMap<(u32, u64), InlineList>,
}
