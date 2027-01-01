//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime: one typed configuration runtime
//!
//! ## Contract
//!
//! - One typed runtime over the generated `Land.ConfigurationModel/1` tables
//!   (`crate::Generated_ConfigurationModel`: 1,179 `PROPERTIES` rows and 34
//!   `DEFAULTS` rows).
//! - `Scope` and `Layers` own the scope model and precedence: `Default < User <
//!   Workspace < WorkspaceFolder < Memory`.
//! - `Property::Find` is the binary-search accessor for the generated model;
//!   `Defaults::Fn` resolves the generated default tree once per process (a
//!   pure function of the compile-time generated rows) and returns a clone,
//!   `ExtensionDefaults::Fn` folds the scanned extensions' contributed
//!   `contributes.configuration` / `configurationDefaults` defaults onto that
//!   tree for the startup merge, and `Defaults::ResolveProperty` resolves one
//!   property default.
//! - `ExtensionProperties` is the typed registry of the scanned extensions'
//!   `contributes.configuration` property metadata (`Type`, `Enum`, `Scope`,
//!   `Description`); `Validate::ValueFor` checks extension-declared keys
//!   against it after the generated model, and
//!   `ExtensionProperties::ConfigurationScopes` projects the
//!   `configurationScopes` init rows the extension host reads.
//! - `Get::Fn` resolves a section read with the `[<language>]` overlay;
//!   `Inspect::Fn` resolves every scope and the effective value precedence
//!   (language-scoped memory > folder > workspace > user > default, then base
//!   memory > folder > workspace > user > default).
//! - `Update::Apply` writes or removes a dotted key or `[<language>]` block;
//!   `Update::SelectLanguage` owns the `scopeToLanguage` rule and
//!   `Update::HasLanguageOverride` owns the existing-language-override check.
//! - `Validate::Value` checks a known generated property's type and enum;
//!   `Validate::Model` validates the generated model rows and defaults. Null
//!   values and unknown keys pass: null removes a setting and user settings may
//!   carry extension-defined keys outside the built-in model.
//! - `Change` is the typed `{ keys, overrides }` change payload;
//!   `ChangedKeys::Fn` derives sorted changed dotted keys from two parsed
//!   settings documents. `PublishConfigurationChange` stays the one Sky/Cocoon
//!   notification sink and consumes `Change`.
//! - `ModelOf::Fn` builds one vanilla `ConfigurationModel` (`{ contents, keys,
//!   overrides }`) and `OverrideIdentifiers::Fn` parses `[<language>]` keys.
//! - `Lookup` is the single dotted-path lookup family used by the runtime,
//!   language helpers and environment lookups.
//!
//! ## Limits
//!
//! - Persistence boundary: configuration layers are plain user-editable
//!   `settings.json` documents (external JSON boundary), not
//!   `Hosted::Persistence` envelope domains. The runtime owns settings layer
//!   semantics and change payloads; atomic file writes stay with the filesystem
//!   writer, and `Hosted::Persistence` keeps its seven declared internal
//!   domains (`memento`, `extension-metadata`, `secret-index`,
//!   `recently-opened`, `sync-userdata`, `dynamic-keybindings`, `ui-state`).
//! - Tree primitives under `Loading::Merge` and `Loading::Language`
//!   (normalization, deep merge, dotted set/remove, language-block matching)
//!   stay pure JSON helpers composed by this runtime.
//! - Wind and Cocoon configuration modules are wire-shape adapters for the
//!   sandbox launch configuration and the ext-host configuration mirror; they
//!   do not walk the generated built-in configuration model.
//!
//! Cohesive mechanism: scope resolution, default resolution, validation,
//! mutation, change payloads and the vanilla model projection all read the one
//! generated configuration model and share the same pure tree primitives.

pub mod Change;

pub mod ChangedKeys;

pub mod Defaults;

pub mod ExtensionDefaults;

pub mod ExtensionProperties;

pub mod Get;

pub mod Inspect;

pub mod Layers;

pub mod Lookup;

pub mod ModelOf;

pub mod OverrideIdentifiers;

pub mod Property;

pub mod Scope;

pub mod Update;

pub mod Validate;

#[cfg(test)]
mod Test;
