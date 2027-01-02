//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::Invocation: fake provider invocations and invokers
//!
//! ## Contract
//!
//! - Leaves build provider-kind and protocol invocation requests and the
//!   immediate and pending invoker closures shared by the provider checks.
//!
//! ## Limits
//!
//! - Fixtures only; no real provider handle, sidecar or extension host is used.

pub mod Immediate;

pub mod Kind;

pub mod Pending;

pub mod PendingProtocol;

pub mod Protocol;
