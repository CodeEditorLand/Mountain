//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test: dispatcher fast-path and span tests
//!
//! ## Contract
//!
//! - Declares the test categories mirroring the dispatcher helpers: `Span`
//!   (`Span::IPCSpanName::Fn` convention tests) and, under
//!   `ReactorDomainCommands`, `DomainFastPath` (tier gate classification and
//!   descriptor admission tests) with its `Support` fixtures.
//! - Each test leaf owns one `#[test] pub fn Fn()`; fixtures are shared in
//!   `Test::Support`.
//!
//! ## Limits
//!
//! - Pure classification tests over the vocabulary constants and descriptor
//!   rows; no IPC request is dispatched and no sidecar is contacted.
//! - The best-effort notification detail tests live in the shared
//!   `Shared::Utilities::ReactorNotify::Test` owner; the local duplicates were
//!   pruned when `NotifyCocoon!` folded into that owner.

#[cfg(feature = "ReactorDomainCommands")]
pub mod Support;

#[cfg(feature = "ReactorDomainCommands")]
pub mod DomainFastPath;

pub mod Span;
