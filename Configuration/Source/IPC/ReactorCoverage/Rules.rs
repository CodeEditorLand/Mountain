//! # LibraryMountain::IPC::ReactorCoverage::Rules: coverage rules derived from existing tables
//!
//! ## Contract
//!
//! - `Build::Fn()` MUST assemble the rule table in this order: explicit discard
//!   rows (`Discard`), alias rows (`Alias`), ext-host delegation rows
//!   (`Delegate`) and native/known/gap rows (`Native`).
//! - `Alias::Fn()` MUST derive one namespace rule per
//!   `Common::IPC::Channel::Route::Alias` row with `Decision::Alias(prefix)`.
//! - `Discard::Fn()` MUST derive a prefix rule per
//!   `Common::IPC::Channel::Route::Swallow` row whose kind is `Discard`, plus
//!   a notification-only rule for every generated telemetry namespace
//!   (`Common::Generated::TransportPolicy::CHANNEL_POLICIES` names containing
//!   `telemetry`) and one for the `logger` namespace.
//! - `Delegate::Fn()` MUST derive ext-host namespace rules from `Swallow` rows
//!   owned by `Cocoon` and from `Tier` rows whose capability is in
//!   `Shape::ExtHost::Tier_Capabilities()`, then predicate rules for
//!   ext-host-owned EffectClaims domains and generated RPC `ExtHost` method
//!   rows.
//! - `Native::Fn()` MUST derive exact native rules from compiled
//!   `ReactorCommands` descriptors, predicate rules from generated RPC
//!   dispatch/gap rows and the Common `Predicate` table, and a known-wire rule
//!   from the Common channel registry; a missing native implementation falls
//!   through the declared chain and finally to `Unavailable`.
//!
//! ## Limits
//!
//! - Every rule is built once into the process plan; building allocates the
//!   rule vector only.
//! - Static reasons name the source table, not the individual row; dynamic row
//!   detail (alias target, gap shape, claim domain) is added by dispatch.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Alias;

pub mod Build;

pub mod Delegate;

pub mod Discard;

pub mod Native;
