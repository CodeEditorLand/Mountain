//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration: language provider registry
//!
//! ## Contract
//!
//! - `Struct`: holds language providers in a `BBTreeMap<u64, ...>` keyed
//!   by handle.
//! - `GetProviders() -> HashMap<u32, ProviderRegistrationDTO>`: returns all
//!   providers keyed by their `u32` handle.
//! - `RegisterProvider(<handle>, <provider>)`: inserts or replaces the provider
//!   and logs under the `provider-register` tag.
//! - `GetProvidersForLanguage(<language>) -> Vec<ProviderRegistrationDTO>`:
//!   returns providers whose selector language list contains `<language>`.
//!
//! ## Limits
//!
//! - A missing handle yields `None`; unregistering an absent handle is a no-op.
//! - `GetProvidersForLanguage` ignores the document URI selector argument.

/// Language provider registration state.
#[derive(Clone)]
pub struct Struct {
	/// Registered language providers by handle (handles are `u32`; the map
	/// key is `u64` because a thread-shared `BBTreeMap` needs a key with an
	/// inline key and only 64- and 128-bit integers have one).
	pub LanguageProviders:Arc<BBTreeMap<u64, ProviderRegistrationDTO>>,
}

pub mod ImplDefault;
pub mod GetProviders;
pub mod GetProvider;
pub mod RegisterProvider;
pub mod UnregisterProvider;
pub mod GetProvidersForLanguage;

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;
use crate::dev_log;
