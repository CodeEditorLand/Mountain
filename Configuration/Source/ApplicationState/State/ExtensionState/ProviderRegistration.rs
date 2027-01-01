//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration: language provider registry
//!
//! ## Contract
//!
//! - `ExtensionStateProviderRegistrationRow`: holds language providers in a
//!   `BBTreeMap<u64, ...>` keyed by handle (reactor mode: a
//!   `Reactor::Handle::Handle` reading the same ordered view from immutable
//!   snapshots).
//! - `GetProviders() -> BBTreeMap<u32, ProviderRegistrationDTO>`: returns all
//!   providers keyed by their `u32` handle.
//! - `RegisterProvider(<handle>, <provider>)`: inserts or replaces the provider
//!   and logs under the `provider-register` tag.
//! - `GetProvidersForLanguage(<language>) -> Vec<ProviderRegistrationDTO>`:
//!   returns providers whose selector language list contains `<language>`.
//! - `GetProvidersForDocument(<DocumentURI>, <language>) ->
//!   Vec<ProviderRegistrationDTO>`: returns providers whose selector accepts
//!   `<DocumentURI>` for `<language>`, applying every present `language`,
//!   `scheme` and `pattern` constraint in ascending handle order.
//!
//! ## Storage modes
//!
//! - Default (`not(feature = "ReactorExtensionState")`): `LanguageProviders` is
//!   the shared `Arc<BBTreeMap<u64, ProviderRegistrationDTO>>` mutated in
//!   place; every writer is synchronous.
//! - `ReactorExtensionState`: `LanguageProviders` is a cheaply cloneable
//!   `Reactor::Handle::Handle`. `Reactor::ProviderRegistrationReactor` solely
//!   owns the table once started and publishes an immutable
//!   `Arc<Reactor::Snapshot::ReactorSnapshotTypeType>` through
//!   `Reactor::Latest` after every write. Reads borrow the latest snapshot with
//!   no mutex and go through the handle's `BBTreeMap`-compatible
//!   `read`/`scan`/`range_cloned`/ `contains_key` facade, so read getters and
//!   read-only callers keep their synchronous signatures and closure shapes.
//!   Writes are typed `Reactor::Command::Command`s sent through the handle's
//!   async write gate.
//! - `Default` never spawns a task: a reactor-mode handle starts with an empty
//!   snapshot and lazily starts its actor on the first write, so
//!   `ProviderRegistration::ExtensionStateProviderRegistrationRow::default()`
//!   is valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorExtensionState` the writers `RegisterProvider` and
//!   `UnregisterProvider` are `async fn`: each sends a typed command to the
//!   owning actor and awaits its reply, sent after the new snapshot is
//!   published. `UnregisterProvider` returns whether a provider existed under
//!   the handle (`bool`); the default-mode signature is `()` and unchanged.
//! - All read getters (`GetProvider`, `GetProviders`,
//!   `GetProvidersForLanguage`) keep their synchronous signatures in both
//!   modes.
//! - Synchronous boundaries that cannot await (Vine host trait methods and the
//!   sync Cocoon notification dispatch) call `RegisterProviderDetached` /
//!   `UnregisterProviderDetached`, which spawn the typed write on Tauri's async
//!   runtime and return immediately.
//!
//! ## Limits
//!
//! - A missing handle yields `None`; unregistering an absent handle is a no-op
//!   that reports `false` in reactor mode.
//! - `GetProvidersForLanguage` is the language-only convenience query and
//!   therefore skips the URI-based `scheme` and `pattern` constraints; use
//!   `GetProvidersForDocument` when a document URI is available.
//! - Reactor-mode snapshots are copy-on-write maps of
//!   `Arc<ProviderRegistrationDTO>`: each write clones the key index and shares
//!   every unchanged provider DTO with earlier snapshots.
//! - Detached writes are applied asynchronously in mailbox order; a reader that
//!   must observe the write should await the async writer instead.

/// Language provider registration state.
#[cfg(not(feature = "ReactorExtensionState"))]
#[derive(Clone)]
pub struct ExtensionStateProviderRegistrationRow {
	/// Registered language providers by handle (handles are `u32`; the map
	/// key is `u64` because a thread-shared `BBTreeMap` needs a key with an
	/// inline key and only 64- and 128-bit integers have one).
	pub LanguageProviders: Arc<BBTreeMap<u64, ProviderRegistrationDTO>>,

	/// Typed provider-registration broker: one owner per provider handle.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

/// Language provider registration state.
///
/// `ReactorExtensionState` mode: `LanguageProviders` is the handle to the
/// provider registration reactor, which owns the table after start. Reads
/// borrow the latest immutable snapshot; writes are typed commands.
#[cfg(feature = "ReactorExtensionState")]
#[derive(Clone)]
pub struct ExtensionStateProviderRegistrationRow {
	/// Handle to the provider registration reactor; reads mirror `BBTreeMap`
	/// over the latest immutable snapshot and writes are typed commands.
	pub LanguageProviders: Reactor::Handle::Handle,

	/// Typed provider-registration broker: one owner per provider handle.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

pub mod GetProviders;

pub mod GetProvider;

pub mod RegisterProvider;

pub mod UnregisterProvider;

pub mod Clear;

pub mod GetProvidersForLanguage;

pub mod GetProvidersForDocument;

/// Detached (spawned) write bridge for synchronous callers (only compiled
/// under `ReactorExtensionState`).
#[cfg(feature = "ReactorExtensionState")]
pub mod Detached;

/// Per-aggregate provider registration reactor (only compiled under
/// `ReactorExtensionState`).
#[cfg(feature = "ReactorExtensionState")]
pub mod Reactor;

#[cfg(all(test, not(feature = "ReactorExtensionState")))]
mod Test;

#[cfg(not(feature = "ReactorExtensionState"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorExtensionState"))]
use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	dev_log,
};
