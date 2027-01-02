//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::InlineList: one inline-completion list entry

/// One inline-completion list entry.
#[derive(Clone, Debug)]
pub(crate) struct TypesInlineList {
	/// Request id that produced the list, when the caller supplied one.
	pub(crate) RequestID: Option<String>,

	/// Current phase.
	pub(crate) Phase: Phase,
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::Phase::TypesPhaseEnum as Phase;
