//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Registry: the process-local lifecycle registry

/// The process-local lifecycle registry.
#[derive(Default)]
pub(crate) struct TypesRegistryRow {
	/// Registered providers by handle.
	pub(crate) Providers: bbtree::unsync::BBTreeMap<u32, Provider>,

	/// Sessions by `(handle, kind, sessionId)`.
	pub(crate) Sessions: bbtree::unsync::BBTreeMap<(u32, Kind, u64), Session>,

	/// Inline-completion lists by `(handle, pid)`.
	pub(crate) InlineLists: bbtree::unsync::BBTreeMap<(u32, u64), InlineList>,
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::{
	InlineList::TypesInlineList as InlineList,
	Kind::TypesKindEnum as Kind,
	Provider::TypesProvider as Provider,
	Session::TypesSession as Session,
};
