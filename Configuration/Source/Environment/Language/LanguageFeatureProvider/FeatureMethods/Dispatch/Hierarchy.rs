//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Hierarchy: hierarchy provider resolution and forwarding
//!
//! ## Contract
//!
//! - `Request(<Environment>, <ProviderType>, <Item>, <Method>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: reads the `sessionId` and
//!   `itemId` strings (`_sessionId`/`_itemId` accepted first) and the optional
//!   provider `handle` from the item DTO; resolves the registration by that
//!   handle when it is registered for `<ProviderType>`, otherwise resolves the
//!   item's `uri`/`resource` and asks
//!   `ProviderLookup::Lookup::GetMatchingProvider::Fn`; invokes `<Method>` with
//!   `[handle, sessionId, itemId]`.
//! - `MUST` send `[handle, sessionId, itemId]` as strings so Cocoon's
//!   `HierarchyArgsOf` accepts the call (mechanism: `Value::String`).
//! - `MUST` reconcile the lifecycle against the live `LanguageProviders` map
//!   before resolving the handle and ensure a lifecycle provider entry for a
//!   handle-resolved registration, so RPC-boundary registrations that bypass
//!   `Registration::RegisterProvider` stay consistent with `$release*`.
//! - Refuses a missing session id, item id, provider or parseable URI by
//!   returning `Ok(None)` (mechanism: `let ... else` and `match`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate that the item belongs to the resolved provider's
//!   document; a handle wins over the URI lookup.
//! - A numeric session/item id is stringified; other non-string shapes are
//!   refused as missing.
//! - Does not deserialise the reply; the caller owns the DTO shape.

/// TextOf.
#[path = "Hierarchy/TextOf.rs"]
pub mod TextOf;

/// URLOf.
#[path = "Hierarchy/URLOf.rs"]
pub mod URLOf;

/// Request.
#[path = "Hierarchy/Request.rs"]
pub mod Request;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::Value;

use url::Url;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;
