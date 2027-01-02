//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Provider: one registered provider entry

/// One registered provider entry.
#[derive(Clone, Debug)]
pub(crate) struct TypesProvider {
	/// Provider kind.
	pub(crate) Kind: Kind,

	/// Current provider phase.
	pub(crate) Phase: Phase,

	/// Number of live sessions owned by the provider.
	pub(crate) SessionCount: u32,
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::{Kind::TypesKindEnum as Kind, Phase::TypesPhaseEnum as Phase};
