//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Registry: leaf

/// The process-local lifecycle registry.
#[derive(Default)]
pub(crate) struct Struct {
	/// Registered providers by handle.
	pub(crate) Providers:bbtree::unsync::BBTreeMap<u32, Provider>,

	/// Sessions by `(handle, kind, sessionId)`.
	pub(crate) Sessions:bbtree::unsync::BBTreeMap<(u32, Kind, u64), Session>,

	/// Inline-completion lists by `(handle, pid)`.
	pub(crate) InlineLists:bbtree::unsync::BBTreeMap<(u32, u64), InlineList>,
}

use std::{
	sync::{LazyLock, Mutex},
};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::{
	InlineList::Struct as InlineList,
	Kind::Enum as Kind,
	Provider::Struct as Provider,
	Session::Struct as Session,
};
