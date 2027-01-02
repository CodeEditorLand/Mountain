//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Session: one item/session entry

/// One item/session entry.
#[derive(Clone, Debug)]
pub(crate) struct TypesSession {
	/// Current phase.
	pub(crate) Phase: Phase,

	/// Number of items recorded for the session.
	pub(crate) ItemCount: u32,
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::Phase::TypesPhaseEnum as Phase;
