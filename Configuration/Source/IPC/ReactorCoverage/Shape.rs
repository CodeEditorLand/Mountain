//! # LibraryMountain::IPC::ReactorCoverage::Shape: method-shape flags and heuristics
//!
//! ## Contract
//!
//! - `Split::Fn(command)` MUST return `(namespace, method)` where `namespace`
//!   is the text before the first `:` or `.` and `method` is the text after the
//!   last `:` or `.` (the whole command when it has neither).
//! - `Known::Fn(command)` MUST return the `Common::IPC::Channel::Enum` for a
//!   known wire, or `None`.
//! - `Priority::Fn(command)` MUST return the known channel's `Priority` lane,
//!   or `None` for an unknown wire.
//! - `Flags::Fn(command)` MUST set `KNOWN`, the `HIGH_PRIORITY`/`LOW_PRIORITY`
//!   lane flags, exactly one of `NOTIFICATION`/`REQUEST`, and `EXTENSION_HOST`
//!   when an ext-host-owned EffectClaims domain claims the method or its bare
//!   method segment.
//! - `IsNotification::Fn(command)` MUST recognize telemetry/logger event shapes
//!   and lifecycle/event method names.
//! - `Claim::Domain(command)` MUST check the full command, its `:` bare
//!   segment, its `.` bare segment and its `$`-stripped form against
//!   `crate::EffectClaims::Domain` in that order.
//! - `Claim::IsExtHostOwned(command)` MUST be true only when that domain is one
//!   of the explicit `Ext_Host_Domains()`.
//! - `ExtHost::Namespace(namespace)` MUST be true when a
//!   `Common::IPC::Channel::Route::Tier` row maps the namespace to one of the
//!   explicit ext-host `Tier_Capabilities()`.
//!
//! ## Limits
//!
//! - Heuristics inspect the method string only; they never inspect arguments.
//! - `IsNotification` is a heuristic delegated to `IPC::Notification::Fn`, the
//!   single owner: telemetry namespaces (case-insensitive `telemetry`
//!   substring), logger events and event-like method prefixes/suffixes.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Claim;

pub mod ExtHost;

pub mod Flags;

pub mod IsNotification;

pub mod Known;

pub mod Priority;

pub mod Split;
