//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::InlineList: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::Phase::Enum as Phase;
/// One inline-completion list entry.
#[derive(Clone, Debug)]
pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) struct Struct {
	/// Request id that produced the list, when the caller supplied one.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) RequestId:Option<String>,

	/// Current phase.
	pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) Phase:Phase,
}
