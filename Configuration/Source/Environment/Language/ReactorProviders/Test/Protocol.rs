//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Protocol: provider protocol wire and proactor tests
//!
//! ## Contract
//!
//! - Covers protocol wire detection against the derived catalog and the
//!   protocol
//! - path of the shared proactor: admission and invocation preservation,
//!   refusal
//! - of catalogued notification methods and cancellation completion routing.
//!
//! ## Limits
//!
//! - Tests use fake protocol invokers only; no sidecar, Vine connection or
//!   Tauri
//! - application is started.

pub mod CancellationCompletion;

pub mod RejectNotifications;

pub mod ValidateAdmitInvocation;

pub mod WireDetection;
