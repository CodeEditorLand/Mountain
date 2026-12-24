//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Session: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::Phase::Enum as Phase;
/// One item/session entry.
#[derive(Clone, Debug)]
pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) struct Struct {
	/// Current phase.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) Phase:Phase,

	/// Number of items recorded for the session.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) ItemCount:u32,
}
