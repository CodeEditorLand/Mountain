//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Provider: leaf

/// One registered provider entry.
#[derive(Clone, Debug)]
pub(crate) struct Struct {
	/// Provider kind.
	pub(crate) Kind:Kind,

	/// Current provider phase.
	pub(crate) Phase:Phase,

	/// Number of live sessions owned by the provider.
	pub(crate) SessionCount:u32,
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::Phase::Enum as Phase;
use super::Kind::Enum as Kind;
