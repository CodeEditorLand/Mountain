//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Phase: one phase of the provider/session state machine

/// One phase of the provider/session state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypesPhaseEnum {
	/// The provider handle was registered.
	ProviderRegistered,

	/// A provide reply carried a cache id and the session was recorded.
	ItemProvided,

	/// A resolve callback was requested for the session.
	ResolveRequested,

	/// The resolve callback returned.
	Resolved,

	/// The release callback ran and the session was removed.
	Released,
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::super::Registry::{
	Lifecycle::ProviderRegistered::Fn as ProviderRegistered,
	Sessions::{
		Released::Fn as Released,
		ResolveRequested::Fn as ResolveRequested,
		Resolved::Fn as Resolved,
	},
};
