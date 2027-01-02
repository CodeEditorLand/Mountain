//! # LibraryMountain::IPC::ReactorConformance::Providers::Support: provider conformance fixtures
//!
//! ## Contract
//!
//! - Leaves build provider-kind and protocol invocations, the immediate and
//!   pending fake invokers, the drop flag guard, the bounded condition poll and
//!   the broadcast completion-event await shared by the provider checks.
//!
//! ## Limits
//!
//! - Fixtures only; no sidecar, extension host or live provider connection is
//!   opened.

pub mod DropFlag;

pub mod Eventually;

pub mod Invocation;

pub mod NextEvent;
