//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata: registration metadata and semantic-token legend
//!
//! ## Contract
//!
//! - `CanonicalTokenTypes` / `CanonicalTokenModifiers` are the fixed legend
//!   shared by Mountain's semantic-token re-encoding and Sky's wildcard
//!   semantic-token providers. The order is part of the wire contract.
//! - `RegistrationMetadata(<Environment>) -> Value` reads every
//!   `ProviderRegistrationDTO` in
//!   `ApplicationState.Extension.ProviderRegistration.LanguageProviders` and
//!   aggregates the registration options: semantic-token legends, completion /
//!   signature-help / on-type trigger characters, document-drop and
//!   document-paste mime types and edit kinds, and code-action kinds. The reply
//!   is deterministic (providers sorted by handle, unions sorted); its
//!   aggregate `legend` appends any custom semantic-token types/modifiers
//!   contributed by providers to the canonical names.
//! - `NormalizeSemanticTokenReply(<Environment>, <Handle>, <Reply>) -> Value`
//!   re-encodes a full or delta semantic-token reply from the provider's own
//!   legend (`Options.arguments[2]` or `Options.legend`) into one process-wide
//!   extended legend (the canonical types/modifiers followed by every
//!   provider-specific type/modifier not already present, providers ordered by
//!   handle) and adds `_legend` so Sky can expose `getLegend()`. Custom token
//!   types and modifiers therefore round-trip instead of collapsing to
//!   `variable`/being dropped; a token type name absent from both legends still
//!   maps to `variable`.
//! - `MUST` tolerate missing or malformed options: a provider without a legend
//!   leaves its token data untouched and still receives `_legend`.
//!
//! ## Limits
//!
//! - Custom semantic-token types are appended to the canonical list in the
//!   process-wide legend used by both the reply's `_legend` and
//!   `RegistrationMetadata`'s aggregate `legend` (canonical names first, then
//!   provider handle order), so metadata refreshes stay index-compatible with
//!   remapped token data. Semantic-token modifier bitmasks are 64-bit, so
//!   provider modifiers beyond the 64th bit position (or appended past 64 total
//!   modifiers) cannot be represented and are dropped.
//! - Metadata is read from `ProviderRegistrationDTO.Options`, which stores the
//!   MainThread positional arguments under `arguments` for camelCase
//!   registrations; the snake-case/gRPC registration paths persist the payload
//!   (or its `options` object) as `Options` when the sender supplied it.
//! - The typed gRPC `RegisterProviderRequest` proto has no options field, so
//!   the `Provider/Register*` handlers still persist `Options: None`; the
//!   snake-case notification and the JSON `RegisterLanguageProvider` path are
//!   the ones that carry options.
//!
//! Cohesive mechanism: this module owns option parsing and legend translation.

pub mod Legend;

pub mod Registration;

pub mod Reply;

use std::collections::BTreeSet;

use serde_json::{Value, json};

use Common::LanguageFeature::DTO::ProviderType;

pub use Legend::*;

pub use Registration::*;

pub use Reply::*;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
