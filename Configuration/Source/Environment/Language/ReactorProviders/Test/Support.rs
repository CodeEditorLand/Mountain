//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Support: provider test fixtures
//!
//! ## Contract
//!
//! - Leaves build provider invocations, the immediate fake invoker, the bounded
//! - condition poll, the broadcast completion-event await and the drop flag
//!   guard
//! - shared by the catalog, protocol and proactor tests.
//!
//! ## Limits
//!
//! - Fixtures only; no sidecar, extension host or live provider connection is
//! - opened.

pub mod DropFlag;

pub mod Eventually;

pub mod ImmediateInvoker;

pub mod KindInvocation;

pub mod NextEvent;
