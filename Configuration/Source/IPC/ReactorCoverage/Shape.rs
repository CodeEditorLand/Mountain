//! # LibraryMountain::IPC::ReactorCoverage::Shape: method-shape flags and heuristics
//!
//! ## Contract
//!
//! - `Known::Fn(command)` MUST return the `Common::IPC::Channel::Enum` for a
//!   known wire, or `None`.
//! - `Priority::Fn(command)` MUST return the known channel's `Priority` lane,
//!   or `None` for an unknown wire.
//! - `Flags::Fn(command)` MUST set `KNOWN`, the `HIGH_PRIORITY`/`LOW_PRIORITY`
//!   lane flags, exactly one of `NOTIFICATION`/`REQUEST`, and `EXTENSION_HOST`
//!   when an ext-host-owned EffectClaims domain claims the method or its bare
//!   method segment.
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
//! - Notification/Split classification is owned directly by
//!   `IPC::Notification::{Fn,Split}`; this module keeps no wrapper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Claim;

pub mod ExtHost;

pub mod Flags;


pub mod Known;

pub mod Priority;

