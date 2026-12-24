//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Provider: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::Phase::Enum as Phase;
use super::Kind::Enum as Kind;
/// One registered provider entry.
#[derive(Clone, Debug)]
pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) struct Struct {
	/// Provider kind.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) Kind:Kind,

	/// Current provider phase.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) Phase:Phase,

	/// Number of live sessions owned by the provider.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) SessionCount:u32,
}
